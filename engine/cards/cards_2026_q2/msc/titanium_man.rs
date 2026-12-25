// Generated from the card store by `just card header`: notes go below the end marker.
//! Titanium Man {2}{B}{B}
//! Legendary Artifact Creature — Human Villain, 3/4
//!
//! Whenever Titanium Man attacks, choose one —
//! • Titanium Man gains flying until end of turn.
//! • Titanium Man deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread bbbd8fbfa32d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitaniumMan
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(&deal_damage_to_any_target(1), &[TargetSpec::any_target()]),
        ])),
    ])
    .card();
