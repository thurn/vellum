// Generated from the card store by `just card header`: notes go below the end marker.
//! The Master, Mesmerist {2}{U}{B}
//! Legendary Creature — Time Lord Rogue, 3/3
//!
//! {T}: Target creature an opponent controls with power less than or equal to The Master's power
//! gains skulk until end of turn. Goad it. (A creature with skulk can't be blocked by creatures
//! with greater power.)
//! Whenever a creature with skulk deals combat damage to one of your opponents, put a +1/+1 counter
//! on The Master and draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::TheMasterMesmerist
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::stat(Stat::Power, Comparison::AtMost, StatValue::SourcePower),
                ]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::SKULK)],
                    Duration::EndOfTurn,
                ),
                goad(target()),
            ])),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::SKULK),
                ])),
                Dealing::Combat,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            draw(you(), 1),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASTER: &str = Card::TheMasterMesmerist;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the targeted creature is goaded and must attack")
                .battlefield(P0, &[MASTER])
                .battlefield(P1, &[Prop::Vanilla])
                .library(P0, &[Prop::Vanilla; 3])
                .library(P1, &[Prop::Vanilla; 3])
                .actions(&[
                    ME.activates(MASTER, 0),
                    Resolve,
                    advance_to(2, TurnStep::DeclareBlockers),
                    THEM.tapped(Prop::Vanilla, 1),
                ]),
        ];
}
