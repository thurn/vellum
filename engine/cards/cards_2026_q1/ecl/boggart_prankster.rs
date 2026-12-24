// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Prankster {1}{B}
//! Creature — Goblin Warrior, 1/3
//!
//! Whenever you attack, target attacking Goblin you control gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 01965a57b0e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoggartPrankster
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Goblin),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
