// Generated from the card store by `just card header`: notes go below the end marker.
//! Screaming Swarm {5}{U}
//! Creature — Bird Horror, 4/4
//!
//! Flying
//! Whenever you attack with one or more creatures, target player mills that many cards. (To mill a
//! card, a player puts the top card of their library into their graveyard.)
//! {2}{U}: Put this card from your graveyard into your library second from the top.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreamingSwarm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::ANY,
        ))
        .target(&TargetSpec::player())
        .effect(&Effect::Mill {
            player: target_player(),
            count: Amount::Carried,
        }),
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .in_graveyard()
            .effect(&put_into_library(this(), LibraryPosition::FromTop(2))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
