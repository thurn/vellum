// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, the Firebrand {3}{R}
//! Legendary Planeswalker — Chandra, loyalty 3
//!
//! +1: Chandra deals 1 damage to any target.
//! −2: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose
//! new targets for the copy.
//! −6: Chandra deals 6 damage to each of up to six targets.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandraTheFirebrand
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::loyalty(-2)).effect(&delay(3)),
        Ability::activated(Cost::loyalty(-6))
            .target(&TargetSpec::any_target().range(0, 6))
            .effect(&deal_damage_to_any_target(6)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();
