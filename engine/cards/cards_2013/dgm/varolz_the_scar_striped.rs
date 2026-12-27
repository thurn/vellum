// Generated from the card store by `just card header`: notes go below the end marker.
//! Varolz, the Scar-Striped {1}{B}{G}
//! Legendary Creature — Troll Warrior, 2/2
//!
//! Each creature card in your graveyard has scavenge. The scavenge cost is equal to its mana cost.
//! (Exile a creature card from your graveyard and pay its mana cost: Put a number of +1/+1 counters
//! equal to that card's power on target creature. Scavenge only as a sorcery.)
//! Sacrifice another creature: Regenerate Varolz.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature card in your graveyard".
const YOUR_CREATURE_CARDS: Filter =
    Filter::All(&[creature(), yours(), Filter::InZone(Zone::Graveyard)]);

pub static CARD: CardDef = Printed::VarolzTheScarStriped
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(YOUR_CREATURE_CARDS),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&regenerate(this())),
    ])
    .grants(&[Ability::scavenge_for_its_mana_cost()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VAROLZ: &str = Card::VarolzTheScarStriped;
    const BEARS: &str = Prop::GreenCreature;
    const WURM: &str = Card::BoneyardWurm;
    const WALKER: &str = Card::HangarbackWalker;
    const BEETLE: &str = Card::DrudgeBeetle;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A creature card is scavenged for its own mana cost under Varolz")
            .battlefield(P0, &[VAROLZ, Card::Forest, Card::Forest])
            .graveyard(P0, &[BEARS])
            .actions(&[
                ME.activates_given(BEARS, 0),
                ME.has(Zone::Exile, BEARS, 1),
                ME.tapped(Card::Forest, 2),
                Resolve,
                ME.counters(VAROLZ, CounterKind::PlusOne, 2),
            ]),
        // Its ruling: "The number of counters that a card's scavenge ability puts on a creature is
        // based on the card's power as it last existed in the graveyard." Boneyard Wurm counted
        // itself and the other creature card there.
        Scenario::new("Boneyard Wurm is scavenged for the power it had in the graveyard")
            .interaction(&[WURM])
            .battlefield(P0, &[VAROLZ, Card::Forest, Card::Forest])
            .graveyard(P0, &[WURM, BEARS])
            .actions(&[
                ME.activates_given(WURM, 0),
                Resolve,
                ME.counters(VAROLZ, CounterKind::PlusOne, 2),
            ]),
        // Its ruling: "If the creature card you scavenge has {X} in its mana cost, X is 0."
        Scenario::new("A creature card with X in its mana cost is scavenged for X of 0")
            .interaction(&[WALKER])
            .battlefield(P0, &[VAROLZ, Card::Forest, Card::Forest])
            .graveyard(P0, &[WALKER])
            .actions(&[
                ME.activates_given(WALKER, 0),
                ME.tapped(Card::Forest, 0),
                Resolve,
                ME.has(Zone::Exile, WALKER, 1),
                ME.counters(VAROLZ, CounterKind::PlusOne, 0),
            ]),
        // Its ruling: Varolz's ability doesn't affect the cost of a card's other scavenge ability,
        // {5}{G} here, which two lands can't pay.
        Scenario::new("A card with a scavenge ability of its own has Varolz's too")
            .interaction(&[BEETLE])
            .battlefield(P0, &[VAROLZ, Card::Forest, Card::Forest])
            .graveyard(P0, &[BEETLE])
            .actions(&[
                ME.activates_given(BEETLE, 0),
                Resolve,
                ME.counters(VAROLZ, CounterKind::PlusOne, 2),
            ]),
    ];
}
