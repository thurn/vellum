// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Guard {1}{W}
//! Creature — Human Soldier, 1/1
//!
//! {T}: Target creature gets +1/+1 until end of turn. When that creature leaves the battlefield
//! this turn, sacrifice this creature. Activate only during combat and only if defending player
//! controls no snow lands.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The snow lands of the player the amount is read for.
const SNOW_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::SNOW),
    yours(),
])));

pub static CARD: CardDef = Printed::KjeldoranGuard
    .abilities(&[
        Ability::activated(Cost::TAP)
            .only_if(&Condition::All(&[
                Condition::During {
                    turn: None,
                    point: TurnPoint::Phase(TurnPhase::Combat),
                },
                // With several defending players, one who controls none is enough.
                Condition::Compare(
                    Amount::Fewest(DEFENDING_PLAYERS, &SNOW_LANDS),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
            ]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Leaves,
                    vellum_card::Subject::Carried(creature()),
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&sacrifice(this())),
    ])
    .card();
