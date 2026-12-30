// Generated from the card store by `just card header`: notes go below the end marker.
//! Shapeshifter {6}
//! Artifact Creature — Shapeshifter, */7-*
//!
//! As this creature enters, choose a number between 0 and 7.
//! At the beginning of your upkeep, you may choose a number between 0 and 7.
//! Shapeshifter's power is equal to the last chosen number and its toughness is equal to 7 minus
//! that number.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NUMBER: ChosenKind = ChosenKind::Number { min: 0, max: 7 };

pub static CARD: CardDef = Printed::Shapeshifter
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::Choose(NUMBER, None))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &sequence(&[
                Effect::ChooseValue {
                    player: Players::You,
                    kind: NUMBER,
                    among: None,
                },
                Effect::LinkChosen,
            ]),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::ChosenNumber,
                &Amount::Difference(&Amount::Fixed(7), &Amount::ChosenNumber),
            )],
        }),
    ])
    .card();
