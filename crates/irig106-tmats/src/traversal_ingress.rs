//! R2a diagnostic ingress. The real I/O-free host connector remains a separate gate.
use crate::{
    CorePacketSource,
    source_observation::{CoreSetupObservation, ProjectionError, SourceLabels},
};
use irig106_core::{
    AdmissionError, Error, ErrorKind, Header, PacketBuf, PoolError, Recovery, Tail, WholeEvent,
    WholePacketReader,
};
use std::io::{self, Read};

/// Bounded cause/location summary, NOT a lossless archive of the original Error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ErrorClass {
    NoCompletePacket(Option<Tail>),
    Io(io::ErrorKind),
    Admission,
    Pool,
    Header,
    RecoveryLimit(u64),
    Unsupported,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ErrorSummary {
    pub(crate) position: u64,
    pub(crate) recovery: Option<Recovery>,
    pub(crate) class: ErrorClass,
}
impl ErrorSummary {
    fn from_actual(error: &Error) -> Self {
        Self {
            position: error.position,
            recovery: error.recovery,
            class: match &error.reason {
                ErrorKind::NoCompletePacket { tail, .. } => ErrorClass::NoCompletePacket(*tail),
                ErrorKind::Io { source, .. } => ErrorClass::Io(source.kind()),
                ErrorKind::Admission { .. } => ErrorClass::Admission,
                ErrorKind::Pool { .. } => ErrorClass::Pool,
                ErrorKind::Header { .. } => ErrorClass::Header,
                ErrorKind::RecoveryLimit { limit, .. } => ErrorClass::RecoveryLimit(*limit),
                _ => ErrorClass::Unsupported,
            },
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Terminal {
    Clean {
        position: u64,
    },
    Tail {
        position: u64,
        tail: Tail,
        recovery: Option<Recovery>,
    },
    Error(ErrorSummary),
}
impl Terminal {
    fn position(self) -> u64 {
        match self {
            Self::Clean { position } | Self::Tail { position, .. } => position,
            Self::Error(error) => error.position,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State {
    Open,
    Refused {
        header: Header,
        summary: ErrorSummary,
    },
    Terminal(Terminal),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum IngressError {
    InconsistentSource,
    RetryRequired,
    NotRefused,
    OrdinalExhausted,
    Projection(ProjectionError),
    UnsupportedEvent,
}
/// Views borrow only this operation's actual packet/error, never retained in state.
pub(crate) enum Observation<'p, 'e> {
    Packet(CoreSetupObservation<'p>),
    Refused {
        original: &'e Error,
        header: Header,
        summary: ErrorSummary,
    },
    Terminal {
        evidence: Terminal,
        original: Option<&'e Error>,
    },
    Fused(Terminal),
}
/// Fixed inline private component, prepaid by the future enclosing producer.
/// Labels are provenance, not source identity. A fresh input/seek needs a fresh
/// scope. No stable-address reader identity or authenticated EOF is claimed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TraversalIngress {
    recording: Option<u64>,
    input: Option<u64>,
    next_ordinal: u64,
    last_position: u64,
    packet_floor: u64,
    state: State,
}
impl TraversalIngress {
    pub(crate) fn new(recording: Option<u64>, input: Option<u64>) -> Self {
        Self {
            recording,
            input,
            next_ordinal: 0,
            last_position: 0,
            packet_floor: 0,
            state: State::Open,
        }
    }
    /// Authorises only a host's explicit whole-packet retry. Does not read, buffer,
    /// change core policy or choose a retry operation on the caller's behalf.
    pub(crate) fn permit_retry(&mut self) -> Result<(), IngressError> {
        if !matches!(self.state, State::Refused { .. }) {
            return Err(IngressError::NotRefused);
        }
        self.state = State::Open;
        Ok(())
    }
    /// Project the actual latest core call. This private diagnostic interface
    /// cannot prove that a host has supplied the latest Result/same traversal;
    /// real connector control flow must establish that before semantic use.
    pub(crate) fn observe<'p, 'e, R: Read>(
        &mut self,
        reader: &WholePacketReader<R>,
        packet: &'p PacketBuf,
        result: &'e Result<Option<WholeEvent>, Error>,
    ) -> Result<Observation<'p, 'e>, IngressError> {
        if matches!(self.state, State::Refused { .. }) {
            return Err(IngressError::RetryRequired);
        }
        let position = reader.position();
        if position < self.last_position {
            return Err(IngressError::InconsistentSource);
        }
        if let State::Terminal(evidence) = self.state {
            if matches!(result, Ok(None))
                && packet.info().is_none()
                && reader.refused_header().is_none()
                && position == evidence.position()
            {
                return Ok(Observation::Fused(evidence));
            }
            return Err(IngressError::InconsistentSource);
        }
        let (observation, state, next) = match result {
            Ok(Some(WholeEvent::Packet)) => {
                let next = self
                    .next_ordinal
                    .checked_add(1)
                    .ok_or(IngressError::OrdinalExhausted)?;
                let source =
                    CorePacketSource::new(packet).ok_or(IngressError::InconsistentSource)?;
                let facts = source.packet_facts();
                if reader.refused_header().is_some()
                    || facts.byte_offset() < self.packet_floor
                    || facts
                        .byte_offset()
                        .checked_add(u64::from(facts.packet_length()))
                        != Some(position)
                {
                    return Err(IngressError::InconsistentSource);
                }
                let projected = CoreSetupObservation::project(
                    source,
                    SourceLabels {
                        recording: self.recording,
                        input: self.input,
                        packet_ordinal: Some(self.next_ordinal),
                    },
                )
                .map_err(IngressError::Projection)?;
                (Observation::Packet(projected), State::Open, next)
            }
            _ => {
                if packet.info().is_some() {
                    return Err(IngressError::InconsistentSource);
                }
                let (observation, state) = match result {
                    Ok(None) => {
                        if reader.refused_header().is_some() {
                            return Err(IngressError::InconsistentSource);
                        }
                        let evidence = Terminal::Clean { position };
                        (
                            Observation::Terminal {
                                evidence,
                                original: None,
                            },
                            State::Terminal(evidence),
                        )
                    }
                    Ok(Some(WholeEvent::Tail { tail, recovery, .. })) => {
                        if reader.refused_header().is_some() {
                            return Err(IngressError::InconsistentSource);
                        }
                        let evidence = Terminal::Tail {
                            position,
                            tail: *tail,
                            recovery: *recovery,
                        };
                        (
                            Observation::Terminal {
                                evidence,
                                original: None,
                            },
                            State::Terminal(evidence),
                        )
                    }
                    Err(error) => {
                        if error.position != position {
                            return Err(IngressError::InconsistentSource);
                        }
                        let summary = ErrorSummary::from_actual(error);
                        if let Some(header) = reader.refused_header() {
                            // Exact pinned-core positioned-refusal protocol, not
                            // a new TMATS recovery policy. No other error retries.
                            if !matches!(
                                &error.reason,
                                ErrorKind::Admission {
                                    source: AdmissionError::HardLimit { .. }
                                        | AdmissionError::TargetLimit,
                                    ..
                                } | ErrorKind::Pool {
                                    source: PoolError::BudgetTooSmall { .. },
                                    ..
                                }
                            ) {
                                return Err(IngressError::InconsistentSource);
                            }
                            (
                                Observation::Refused {
                                    original: error,
                                    header: *header,
                                    summary,
                                },
                                State::Refused {
                                    header: *header,
                                    summary,
                                },
                            )
                        } else {
                            let evidence = Terminal::Error(summary);
                            (
                                Observation::Terminal {
                                    evidence,
                                    original: Some(error),
                                },
                                State::Terminal(evidence),
                            )
                        }
                    }
                    _ => return Err(IngressError::UnsupportedEvent),
                };
                (observation, state, self.next_ordinal)
            }
        };
        // No mutation on a failed projection; all publication is infallible.
        self.state = state;
        self.last_position = position;
        if matches!(&observation, Observation::Packet(_)) {
            self.packet_floor = position;
        }
        self.next_ordinal = next;
        Ok(observation)
    }
}

#[cfg(test)]
mod tests;
