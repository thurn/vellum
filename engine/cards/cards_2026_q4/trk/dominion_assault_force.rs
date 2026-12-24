// Generated from the card store by `just card header`: notes go below the end marker.
//! Dominion Assault Force {3}{G}
//! Creature — Jem'Hadar Warrior, 4/4
//!
//! Vigilance
//! When this creature enters, choose one —
//! • Exile target card from a graveyard.
//! • Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 735e5cc179d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DominionAssaultForce
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &exile(target()),
                &[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)],
            ),
            Mode::new(&surveil(you(), 1), &[]),
        ])),
    ])
    .card();
