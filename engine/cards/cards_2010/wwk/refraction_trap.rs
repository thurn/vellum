// Generated from the card store by `just card header`: notes go below the end marker.
//! Refraction Trap {3}{W}
//! Instant — Trap
//!
//! If an opponent cast a red instant or sorcery spell this turn, you may pay {W} rather than pay
//! this spell's mana cost.
//! Prevent the next 3 damage that a source of your choice would deal to you and/or permanents you
//! control this turn. If damage is prevented this way, Refraction Trap deals that much damage to
//! any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RefractionTrap
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_to_yours_from_chosen_source_then(3, 1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&deals_prevented_damage_to_target()),
    ])
    .casting(&[CastingOption::alternative_if(
        &Condition::CastSpellThisTurn(
            Players::EachOpponent,
            &Filter::All(&[Filter::Colors(Colors::RED), instant_or_sorcery()]),
        ),
        mana("{W}"),
        &[],
    )])
    .card();
