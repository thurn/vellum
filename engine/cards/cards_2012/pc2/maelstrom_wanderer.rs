// Generated from the card store by `just card header`: notes go below the end marker.
//! Maelstrom Wanderer {5}{G}{U}{R}
//! Legendary Creature — Elemental, 7/5
//!
//! Creatures you control have haste.
//! Cascade, cascade (When you cast this spell, exile cards from the top of your library until you
//! exile a nonland card that costs less. You may cast it without paying its mana cost. Put the
//! exiled cards on the bottom in a random order. Then do it again.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaelstromWanderer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::cascade(),
        Ability::cascade(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Countering one cascade trigger leaves the other cascade to cast a spell",
            )
            .interaction(&[Card::Stifle])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Island,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Card::Island])
            .hand(P0, &[Card::MaelstromWanderer])
            .hand(P1, &[Card::Stifle])
            .library(P0, &[Prop::Vanilla, Prop::Vanilla])
            .actions(&[
                ME.casts(Card::MaelstromWanderer),
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: Card::MaelstromWanderer,
                        ability: 1,
                    },
                ),
                stack(3),
                THEM.casts(Card::Stifle),
                THEM.targets(Card::MaelstromWanderer),
                Resolve,
                stack(2),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                Resolve,
                ME.controls(Card::MaelstromWanderer, 1),
            ]),
        ];
}
