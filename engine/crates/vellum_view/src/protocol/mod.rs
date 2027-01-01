//! Building the `PlayerView` protocol ([`vellum_protocol::protocol`]) from one player's
//! [`Observation`](vellum_engine::Observation), so a view carries nothing that player does not
//! know.

pub(crate) mod asker;
mod build;
mod candidates;
mod changeling;
mod costs;
pub(crate) mod decide;
mod defined_pt;
mod escape;
mod event;
pub(crate) mod evidence;
mod exchanged_text;
mod handling;
mod keyword_line;
pub(crate) mod optional;
mod outcome;
mod parity;
mod party;
mod progress;
pub mod rules_text;
mod stack;
mod subject;
mod undergrowth;
mod way_keyword;
mod what;

pub use build::*;
pub use candidates::*;
pub use decide::*;
pub use event::*;
pub use handling::shown;
use outcome::outcome_view;
pub use outcome::{last_loser, loss_reason};
use stack::{stack_item, stack_item_cast, stack_item_read};
pub use vellum_protocol::protocol::*;
pub use way_keyword::WayKeyword;

#[cfg(test)]
mod merged_commander_tests;
#[cfg(test)]
mod team_tests;
#[cfg(test)]
mod tests;
