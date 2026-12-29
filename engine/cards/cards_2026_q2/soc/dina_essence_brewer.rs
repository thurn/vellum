// Generated from the card store by `just card header`: notes go below the end marker.
//! Dina, Essence Brewer {1}{B}{G}
//! Legendary Creature — Dryad Druid, 2/3
//!
//! Whenever you sacrifice a creature, draw a card. This ability triggers only once each turn.
//! {2}, {T}, Sacrifice another creature: You gain X life and put X +1/+1 counters on target
//! creature you control, where X is the sacrificed creature's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DinaEssenceBrewer
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .triggers_once_each_turn()
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
            ],
        ))
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
            },
            Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
