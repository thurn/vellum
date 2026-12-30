// Generated from the card store by `just card header`: notes go below the end marker.
//! Aloy, Savior of Meridian {3}{G}{U}
//! Legendary Creature — Human Warrior, 3/5
//!
//! Vigilance, reach
//! In You, All Things Are Possible — Whenever one or more artifact creatures you control attack,
//! discover X, where X is the greatest power among them. (Exile cards from the top of your library
//! until you exile a nonland card with that mana value or less. Cast it without paying its mana
//! cost or put it into your hand. Put the rest on the bottom in a random order.)
// End of the generated card header.

use crate::prelude::*;

const ARTIFACT_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
]);

pub static CARD: CardDef = Printed::AloySaviorOfMeridian
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        ARTIFACT_CREATURE,
        Declared::ANY,
    ))
    .where_x()
    .effect(&discover!(Amount::Greatest(Stat::Power, &Objects::Carried)))])
    .flavor_words(&[FlavorWord::new(0, "In You, All Things Are Possible")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ALOY: &str = Card::AloySaviorOfMeridian;
    /// A 0/2 artifact creature of mana value 0.
    const THOPTER: &str = Prop::ColorlessCreature;
    /// A creature of mana value 2.
    const BEAR: &str = Prop::GreenCreature;
    /// "Return target ... nonland permanent ... to its owner's hand."
    const BOUNCE: &str = Prop::Removal;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        // The Thopter's power, 3, is still read once it has left (see CR 608.2h), so discover 3
        // offers the Bear.
        Scenario::new("An attacker that left counts with the power it last had")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[ALOY])
            .permanents(
                P0,
                &[Permanent::new(THOPTER).counters(CounterKind::PlusOne, 3)],
            )
            .library(P0, &[BEAR])
            .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
            .hand(P1, &[BOUNCE])
            .actions(&[
                THEM.passes(),
                ME.attacks_with(THOPTER),
                ME.done_attacking(),
                stack(1),
                THEM.casts(BOUNCE),
                THEM.targets(THOPTER),
                Resolve,
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.has(Zone::Hand, BEAR, 1),
            ]),
        // Aloy's power of 3 is not counted, so discover 1 passes over the Bear.
        Scenario::new("Only the artifact creatures count")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[ALOY])
            .permanents(
                P0,
                &[Permanent::new(THOPTER).counters(CounterKind::PlusOne, 1)],
            )
            .library(P0, &[BEAR, THOPTER])
            .actions(&[
                ME.attacks_with(ALOY),
                ME.attacks_with(THOPTER),
                stack(1),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.has(Zone::Hand, THOPTER, 1),
                ME.has(Zone::Hand, BEAR, 0),
            ]),
    ];
}
