//! Builders: the words a card file writes an [`Effect`] in.
//!
//! Each is a `const fn`, so a definition stays a `static`. A builder takes a
//! printed number. Write an instruction whose amount is worked out as its
//! [`Effect`](crate::Effect) variant, with the [`Amount`](crate::Amount) it reads.
//! Reanimate uses [`sequence`] to return the targeted creature card from a graveyard
//! to the battlefield under your control, then uses [`Effect::LoseLife`](crate::Effect::LoseLife)
//! with [`Amount::ManaValue`](crate::Amount::ManaValue) to lose life equal to its mana value.

mod awaken;
mod by_source;
mod casting;
mod control;
mod counters;
mod damage;
mod delays;
mod each_player;
mod faces;
mod filters;
mod flow;
mod guesses;
mod players;
mod prevention;
mod references;
mod replaced_draws;
mod sacrifices;
mod shields;
mod stickers;
mod tokens;
mod turn;
mod typecycling;
mod zones;

pub use awaken::awaken_land;
pub use by_source::*;
pub use casting::*;
pub use control::*;
pub use counters::*;
pub use damage::*;
pub use delays::*;
pub use each_player::*;
pub use faces::*;
pub use filters::*;
pub use flow::*;
pub use guesses::*;
pub use players::*;
pub use prevention::*;
pub use references::*;
pub use replaced_draws::replace_draws_until;
pub use sacrifices::*;
pub use shields::*;
pub use stickers::*;
pub use tokens::*;
pub use turn::*;
pub(crate) use typecycling::is_typecycling_type;
pub use typecycling::{TypecyclingSearch, typecycling_search};
pub use zones::*;

pub use crate::effect::during;
pub use crate::effect::exchange_hand_and_graveyard;
