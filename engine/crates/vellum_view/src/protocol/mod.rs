//! Building the `PlayerView` protocol ([`vellum_protocol::protocol`]) from one player's
//! [`Observation`](vellum_engine::Observation), so a view carries nothing that player does not
//! know.

mod asker;
mod build;
mod candidates;
mod costs;
pub(crate) mod decide;
mod defined_pt;
mod event;
pub(crate) mod evidence;
mod gift;
mod hand_keyword;
mod handling;
mod optional;
mod outcome;
mod parity;
mod progress;
pub mod rules_text;
mod stack;

pub use build::*;
pub use candidates::*;
pub use decide::*;
pub use event::*;
pub use hand_keyword::HandKeyword;
pub use handling::shown;
use outcome::outcome_view;
pub use outcome::{last_loser, loss_reason};
use stack::{stack_item, stack_item_cast, stack_item_read};
pub use vellum_protocol::protocol::*;

#[cfg(test)]
mod tests;
