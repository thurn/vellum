// Generated from the card store by `just card header`: notes go below the end marker.
//! Shyft {4}{U}
//! Creature — Shapeshifter, 4/2
//!
//! At the beginning of your upkeep, you may have this creature become the color or colors of your
//! choice. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shyft
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &sequence(&[
                Effect::Choice(ChoiceEffect::ChooseColors),
                modify(
                    this(),
                    &[Modification::Chosen {
                        kind: ChosenKind::Color,
                        set: true,
                    }],
                    Duration::Indefinite,
                ),
            ]),
        )),
    ])
    .card();
