//! Templates for amounts kept apart from the general ones in `references`.

mod fixed;
mod others;
mod tally;

pub(super) use fixed::fixed_product;
pub(super) use tally::{counters_of, has_done, span_words};
