"""Outcome classifier shared by the runner and fault controls; timings never gate."""
class PolicyFailure(Exception):
    pass
class InvalidInstrumentation(Exception):
    pass

def gate(row):
    if row.get('observer_allocation') or row.get('tracker_growth') or row.get('production_latency') or row.get('copy_domain_misattributed'):
        raise InvalidInstrumentation('observer/window/build attribution')
    if row['outcome'] != 'Complete':
        return 'Incomplete'
    if not row['oracle']:
        raise PolicyFailure('extent/bytes/qualification oracle')
    family = row['family']
    if family == 'core':
        return 'Complete'
    if not row['ledger'] or not row['q22']:
        raise PolicyFailure('Memory A/Q22')
    if (family == 'host' and row['steady']) or family == 'view':
        if any(row['allocations']):
            raise PolicyFailure('Q9/view allocation')
    if family == 'host' and not row['d1']:
        raise PolicyFailure('D1')
    if row['copies'] != row['expected_copies']:
        raise PolicyFailure('copy A (per attempt)')
    return 'Complete'
