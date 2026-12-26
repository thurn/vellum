// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonveil Regent {3}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever you cast a spell, you may discard your hand. If you do, draw a card for each of that
//! spell's colors.
//! When this creature dies, it deals X damage to any target, where X is the number of colors among
//! permanents you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
pub static CARD: CardDef = Printed::MoonveilRegent
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&sequence(&[
            may(
                you(),
                &Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
            ),
            if_then(
                Condition::Did,
                &Effect::Draw {
                    player: you(),
                    count: Amount::ColorsOf(Objects::TriggeredOn),
                },
            ),
        ])),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Distinct(
                    Quality::Color,
                    &permanents(Filter::Whose(&Players::You)),
                ),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REGENT: &str = Card::MoonveilRegent;

    pub const SCENARIOS: &[Scenario] = &[
        // "If you have no cards in hand as Moonveil Regent's first ability resolves, you may
        // still choose to discard your hand."
        Scenario::new("discarding an empty hand still draws for the spell's colors")
            .battlefield(P0, &[REGENT, Card::Forest, Card::Forest])
            .hand(P0, &[Prop::GreenCreature])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                stack(2),
                Resolve,
                ME.yes(),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
