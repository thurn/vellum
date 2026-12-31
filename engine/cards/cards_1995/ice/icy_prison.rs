// Generated from the card store by `just card header`: notes go below the end marker.
//! Icy Prison {U}{U}
//! Enchantment
//!
//! When this enchantment enters, exile target creature.
//! At the beginning of your upkeep, sacrifice this enchantment unless any player pays {3}.
//! When this enchantment leaves the battlefield, return the exiled card to the battlefield under
//! its owner's control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcyPrison
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless_any(
            &sacrifice(this()),
            Players::EachPlayer,
            Cost::mana(mana("{3}")),
        )),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_battlefield(exiled_with_this())),
    ])
    .card();
