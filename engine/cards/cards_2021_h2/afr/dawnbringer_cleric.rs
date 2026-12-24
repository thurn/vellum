// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnbringer Cleric {1}{W}
//! Creature — Human Cleric, 1/3
//!
//! When this creature enters, choose one —
//! • Cure Wounds — You gain 2 life.
//! • Dispel Magic — Destroy target enchantment.
//! • Gentle Repose — Exile target card from a graveyard.
// End of the generated card header.
// Provisional (unread 64cb26a7394c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnbringerCleric
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&gain_life(you(), 2), &[]).costed(ManaCost::NONE, Some("Cure Wounds")),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            )
            .costed(ManaCost::NONE, Some("Dispel Magic")),
            Mode::new(
                &exile(target()),
                &[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)],
            )
            .costed(ManaCost::NONE, Some("Gentle Repose")),
        ])),
    ])
    .card();
