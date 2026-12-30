// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Ire {3}{R}{R}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, this enchantment deals 2 damage to any target. If you're the
//! monarch, it deals 7 damage instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourtOfIre
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::any_target())
            .effect(&if_else(
                Condition::Holds(Players::You, PlayerDesignation::Monarch),
                &deal_damage_to_any_target(7),
                &deal_damage_to_any_target(2),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::instead_if(1, "")])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
