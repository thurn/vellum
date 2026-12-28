// Generated from the card store by `just card header`: notes go below the end marker.
//! Sasaya, Orochi Ascendant {1}{G}{G}
//! Legendary Creature — Snake Monk, 2/3
//!
//! Reveal your hand: If you have seven or more land cards in your hand, flip Sasaya.
//!
//! Sasaya's Essence
//! Legendary Enchantment
//!
//! Whenever a land you control is tapped for mana, add an additional one mana of any type that land
//! produced for each other land you control with the same name as it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other land you control with the same name as it": the other lands are counted apart from
/// the one tapped.
static LAND_YOU_CONTROL: Filter = Filter::All(&[land(), yours()]);

pub static CARD: CardDef = card_with_shape(
    Card::SasayaOrochiAscendant,
    PrintedShape::SasayaOrochiAscendant,
    &[
        Printed::SasayaOrochiAscendant.abilities(&[Ability::activated(Cost::of_parts(&[
            CostPart::RevealHand,
        ]))
        .effect(&if_then(
            Condition::Compare(
                Amount::Count(&cards_in(Zone::Hand, &Players::You, land())),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ),
            &flip(this()),
        ))]),
        Printed::SasayasEssence.abilities(&[Ability::mana_change(&ManaChange::adds(
            Tapped::Your(land()),
            Added::TypeProducedPerNamesake(&LAND_YOU_CONTROL),
        ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SASAYA: &str = Card::SasayaOrochiAscendant;
    const SPIDER: &str = Card::GiantSpider;
    const FOREST: &str = Card::Forest;
    const ESSENCE: &str = "Sasaya's Essence";

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: "If Sasaya's Essence's controller has four Forests and taps one of them for {G},
        // the Essence will add {G}{G}{G} for a total of {G}{G}{G}{G}." One Forest pays for Giant
        // Spider. The Mountain and the opponent's Forest are not counted.
        Scenario::new("seven lands flip it, and one of four Forests makes four mana")
            .interaction(&[SPIDER])
            .battlefield(
                P0,
                &[SASAYA, FOREST, FOREST, FOREST, FOREST, Card::Mountain],
            )
            .hand(
                P0,
                &[
                    FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, SPIDER,
                ],
            )
            .battlefield(P1, &[FOREST])
            .actions(&[
                ME.activates(SASAYA, 0),
                ME.controls(SASAYA, 1),
                Resolve,
                ME.controls(ESSENCE, 1),
                ME.creature(ESSENCE, false),
                ME.casts(SPIDER),
                ME.tapped(FOREST, 1),
                ME.tapped(Card::Mountain, 0),
            ]),
        // Ruling: "You don't need to have seven lands in hand to reveal your hand."
        Scenario::new("six lands in hand can be revealed and flip nothing")
            .battlefield(P0, &[SASAYA])
            .hand(P0, &[Card::Forest; 6])
            .actions(&[ME.activates(SASAYA, 0), Resolve, ME.controls(SASAYA, 1)]),
    ];
}
