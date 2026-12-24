// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalakos Deceiver {3}{U}
//! Creature — Thalakos Wizard, 1/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, gain control
//! of target creature. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (unread 2deb2caad437, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThalakosDeceiver
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(
                Condition::Did,
                &modify(target(), &[Modification::Control], Duration::Indefinite),
            ),
        ]))])
    .card();
