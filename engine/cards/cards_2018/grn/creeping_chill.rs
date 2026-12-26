// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Chill {3}{B}
//! Sorcery
//!
//! Creeping Chill deals 3 damage to each opponent and you gain 3 life.
//! When Creeping Chill is put into your graveyard from your library, you may exile it. If you do,
//! Creeping Chill deals 3 damage to each opponent and you gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreepingChill
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(3),
            },
            gain_life(you(), 3),
        ])),
        Ability::triggered(
            &const { Trigger::put_into_graveyard(Players::You, Some(Zone::Library)) },
        )
        .effect(&sequence(&[
            may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
            if_then(
                Condition::Did,
                &sequence(&[
                    Effect::DealDamage {
                        to: Recipients::Players(each_opponent()),
                        amount: Amount::Fixed(3),
                    },
                    gain_life(you(), 3),
                ]),
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1)
            .joined(&[Join::Stop, Join::And])
            .refers(&[(1, Reference::It), (2, Reference::Name)]),
    ])
    .card();

