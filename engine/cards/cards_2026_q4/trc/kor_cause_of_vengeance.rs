// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor, Cause of Vengeance {1}{R}{W}{B}
//! Legendary Creature — Klingon Warrior Officer, 4/4
//!
//! Whenever you attack, you may sacrifice another creature. If you do, draw a card, then Klingons
//! and Warriors you control get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KLINGONS_AND_WARRIORS: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Klingon),
        Filter::Subtype(Subtype::Warrior),
    ]),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::KorCauseOfVengeance
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            if_then(
                Condition::Did,
                &sequence(&[
                    draw(you(), 1),
                    modify(
                        KLINGONS_AND_WARRIORS,
                        &[Modification::ModifyPt(2, 2)],
                        Duration::EndOfTurn,
                    ),
                ]),
            ),
        ])),
    ])
    .card();
