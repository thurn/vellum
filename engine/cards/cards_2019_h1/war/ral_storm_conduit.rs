// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral, Storm Conduit {2}{U}{R}
//! Legendary Planeswalker — Ral, loyalty 4
//!
//! Whenever you cast or copy an instant or sorcery spell, Ral deals 1 damage to target opponent or
//! planeswalker.
//! +2: Scry 1.
//! −2: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose
//! new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RalStormConduit
    .abilities(&[
        Ability::triggered(&const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) })
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::loyalty(2)).effect(&scry(you(), 1)),
        Ability::activated(Cost::loyalty(-2)).effect(&delay(3)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(2)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();
