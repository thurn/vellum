// Generated from the card store by `just card header`: notes go below the end marker.
//! Prosperous Thief {2}{U}
//! Creature — Human Ninja, 3/2
//!
//! Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever one or more Ninja or Rogue creatures you control deal combat damage to a player, create
//! a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any
//! color.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::AnyOf(&[
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Ninja),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Rogue),
            Filter::Whose(&Players::You),
        ]),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::ProsperousThief
    .abilities(&[
        Ability::ninjutsu(mana("{1}{U}")),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
