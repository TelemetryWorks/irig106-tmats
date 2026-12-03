//! #275 storage prerequisite. No source policy, phase retirement or producer caller.
//! The locator and changed-only queue loans must be reviewed before integration.
mod locator;
mod queues;

#[cfg(test)]
mod tests;
