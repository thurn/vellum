// Generated from the card store by `just card header`: notes go below the end marker.
//! Lae'zel's Acrobatics {3}{W}
//! Instant
//!
//! Exile all nontoken creatures you control, then roll a d20.
//! 1—9 | Return those cards to the battlefield under their owner's control at the beginning of the
//! next end step.
//! 10—20 | Return those cards to the battlefield under their owner's control, then exile them
//! again. Return those cards to the battlefield under their owner's control at the beginning of the
//! next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaezelsAcrobatics
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            exile(permanents(Filter::All(&[nontoken(), creature(), yours()]))),
            Effect::roll_d(
                20,
                &[
                    row(1, 9, &[delay_with(1, Objects::ExiledThisWay)]),
                    row(
                        10,
                        20,
                        &[
                            return_to_battlefield(Objects::ExiledThisWay),
                            exile(those()),
                            // Only the cards exiled again, so one that could not return the
                            // first time, as under Containment Priest, stays in exile.
                            delay_with(1, those()),
                        ],
                    ),
                ],
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
