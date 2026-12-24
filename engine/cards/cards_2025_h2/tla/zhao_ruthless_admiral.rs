// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhao, Ruthless Admiral {2}{B/R}{B/R}
//! Legendary Creature — Human Soldier, 3/4
//!
//! Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)
//! Whenever you sacrifice another permanent, creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread aa3e76826ca0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ZhaoRuthlessAdmiral
        .abilities(
            &[
                firebending(2),
                Ability::triggered(
                    &const {
                        Trigger::sacrifices(
                            Players::You,
                            vellum_card::Subject::Another(Filter::Any),
                        )
                    },
                )
                .effect(&modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                )),
            ],
        )
        .card();
