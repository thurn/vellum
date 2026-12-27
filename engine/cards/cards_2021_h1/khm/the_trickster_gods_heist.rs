// Generated from the card store by `just card header`: notes go below the end marker.
//! The Trickster-God's Heist {2}{U}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — You may exchange control of two target creatures.
//! II — You may exchange control of two target nonbasic, noncreature permanents that share a card
//! type.
//! III — Target player loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONBASIC_NONCREATURE: Filter = Filter::All(&[
    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
    Filter::Not(&Filter::Types(Types::CREATURE)),
]);

pub static CARD: CardDef = Printed::TheTricksterGodsHeist
    .abilities(&[
        Ability::chapter(1)
            .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
            .effect(&may(you(), &exchange_control(nth_target(0), nth_target(1)))),
        Ability::chapter(2)
            .targeting(&[
                TargetSpec::permanent(NONBASIC_NONCREATURE),
                TargetSpec::permanent(NONBASIC_NONCREATURE).sharing_card_type_with(0),
            ])
            .effect(&may(you(), &exchange_control(nth_target(0), nth_target(1)))),
        Ability::chapter(3)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                lose_life(target_player(), 3),
                gain_life(you(), 3),
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HEIST: &str = Card::TheTricksterGodsHeist;

    pub const SCENARIOS: &[Scenario] = &[
        // Chapter I finds no creature. The Heist is an enchantment, which shares no card type
        // with either artifact, so the artifacts are the one pair for chapter II.
        Scenario::new("chapter II exchanges two permanents that share a card type")
            .hand(P0, &[HEIST])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::Equipment,
                ],
            )
            .battlefield(P1, &[Prop::Artifact])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(HEIST),
                Resolve,
                stack(0),
                advance_to(3, TurnStep::Draw),
                ME.passes(),
                ME.counters(HEIST, CounterKind::Lore, 2),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::Equipment),
                Resolve,
                ME.yes(),
                ME.controls(Prop::Artifact, 1),
                THEM.controls(Prop::Equipment, 1),
            ]),
    ];
}
