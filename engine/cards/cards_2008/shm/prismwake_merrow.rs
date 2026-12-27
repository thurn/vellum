// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismwake Merrow {2}{U}
//! Creature — Merfolk Wizard, 2/1
//!
//! Flash
//! When this creature enters, target permanent becomes the color or colors of your choice until end
//! of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismwakeMerrow
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ChooseColors),
            modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::Color,
                    set: true,
                }],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
