//! The `PlayerView` protocol (architecture §19.2, decision D14): what the UI draws. The
//! session builds each view from one player's observation of the game, so it carries nothing
//! that player does not know.

mod cost_target;
mod decision;
mod digest;
mod event;
mod names;
mod neutral;
mod outcome;
mod player_facts;
mod players;
mod shown;
mod side;
mod stops;
mod transfer;
mod view;

pub use cost_target::*;
pub use decision::*;
pub use digest::ViewDigest;
pub use event::*;
pub use names::*;
pub use outcome::*;
pub use player_facts::*;
pub use players::*;
pub use side::Side;
pub use stops::*;
pub use transfer::TransferView;
pub use view::*;

pub(super) const fn one_u64() -> u64 {
    1
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes the field by reference"
)]
pub(super) const fn is_one_u64(n: &u64) -> bool {
    *n == 1
}
