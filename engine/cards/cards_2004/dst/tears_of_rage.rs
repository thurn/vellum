// Generated from the card store by `just card header`: notes go below the end marker.
//! Tears of Rage {2}{R}{R}
//! Instant
//!
//! Cast this spell only during the declare attackers step.
//! Attacking creatures you control get +X/+0 until end of turn, where X is the number of attacking
//! creatures. Sacrifice those creatures at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Attacking,
    Filter::Whose(&Players::You),
]));
const ATTACKERS: Amount = Amount::Count(&permanents(Filter::All(&[creature(), Filter::Attacking])));

pub static CARD: CardDef = Printed::TearsOfRage
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::Step(TurnStep::DeclareAttackers),
    })
    .abilities(&[
        Ability::spell().where_x().effect(&sequence(&[
            modify(
                YOURS,
                &[Modification::pt_by(
                    &ATTACKERS,
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                )],
                Duration::EndOfTurn,
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEARS: &str = Card::TearsOfRage;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the attackers get +X/+0 and are sacrificed at the next end step")
                .battlefield(
                    P0,
                    &[
                        Prop::Vanilla,
                        Prop::Vanilla,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[TEARS])
                .library(P0, &[Card::Island, Card::Island])
                .at(2, P1, TurnStep::PostcombatMain)
                .actions(&[
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    ME.attacks_with(Prop::Vanilla),
                    ME.casts(TEARS),
                    Resolve,
                    advance_to(3, TurnStep::PostcombatMain),
                    advance_to(3, TurnStep::End),
                    Resolve,
                    ME.has(Zone::Graveyard, Prop::Vanilla, 2),
                ]),
        ];
}
