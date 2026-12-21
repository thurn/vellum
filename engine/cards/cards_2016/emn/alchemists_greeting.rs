// Generated from the card store by `just card header`: notes go below the end marker.
//! Alchemist's Greeting {4}{R}
//! Sorcery
//!
//! Alchemist's Greeting deals 4 damage to target creature.
//! Madness {1}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 0896c642572e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlchemistsGreeting
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{R}"))])
    .card();
