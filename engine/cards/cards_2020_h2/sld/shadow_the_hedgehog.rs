// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow the Hedgehog {B}{B}{R}{R}
//! Legendary Creature — Hedgehog Mercenary, 4/2
//!
//! Haste
//! Whenever Shadow the Hedgehog or another creature you control with flash or haste dies, draw a
//! card.
//! Chaos Control — Each spell you cast has split second if mana from an artifact was spent to cast
//! it. (As long as it's on the stack, players can't cast spells or activate abilities that aren't
//! mana abilities.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowTheHedgehog
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Dies,
            vellum_card::Subject::ThisOr(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::AnyOf(&[
                    Filter::Keywords(Keywords::FLASH),
                    Filter::Keywords(Keywords::HASTE),
                ]),
            ])),
        ))
        .effect(&draw(you(), 1)),
        Ability::rule_change(&RuleChange::spells_have_split_second(
            Filter::PaidWithManaFrom(Types::ARTIFACT),
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Chaos Control")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHADOW: &str = Card::ShadowTheHedgehog;
    const MYR: &str = Card::SilverMyr;

    /// Player 0 has Shadow and a spell to cast, and player 1 could return a permanent to its
    /// owner's hand in response.
    const fn answered(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[Prop::Removal])
            .battlefield(
                P1,
                &[Prop::Vanilla, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[Prop::Removal])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // An artifact creature is an artifact. Nobody may respond, so the spell resolves at once.
        answered("Shadow's spell has split second if an artifact's mana was spent to cast it")
            .interaction(&[MYR])
            .battlefield(P0, &[SHADOW, MYR, Card::Island, Card::Island])
            .actions(&[
                ME.casts(Prop::Removal),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        answered("Shadow gives no split second to a spell paid for with lands")
            .battlefield(P0, &[SHADOW, Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(Prop::Removal),
                THEM.casts(Prop::Removal),
                THEM.targets(SHADOW),
                Resolve,
                ME.has(Zone::Hand, SHADOW, 1),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
    ];
}
