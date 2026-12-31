// Generated from the card store by `just card header`: notes go below the end marker.
//! Life and Limb {3}{G}
//! Enchantment
//!
//! All Forests and all Saprolings are 1/1 green Saproling creatures and Forest lands in addition to
//! their other types. (They're affected by summoning sickness.)
// End of the generated card header.

use crate::prelude::*;

/// Life and Limb depends on Blood Moon in layer 4 ([CR 613.8a]). Apply Blood Moon first
/// regardless of timestamps. A Dryad Arbor it changes to a Mountain no longer qualifies
/// as a Forest.
///
/// [CR 613.8a]: https://yawgatog.com/resources/magic-rules/#R6138a
pub static CARD: CardDef = Printed::LifeAndLimb
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Subtype(Subtype::Saproling),
        ])),
        condition: None,
        modifications: &[
            Modification::AddTypes(Types::CREATURE.union(Types::LAND)),
            Modification::AddSubtype(Subtype::Saproling),
            Modification::AddSubtype(Subtype::Forest),
            Modification::SetColors(Colors::GREEN),
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LIFE_AND_LIMB: &str = Card::LifeAndLimb;

    // Life and Limb costs {3}{G}, which no land in a scenario pays for, so it starts on the
    // battlefield. A Plains in P0's hand keeps the game in P0's main phase where nothing else
    // would give P0 a decision.
    pub const SCENARIOS: &[Scenario] = &[
        // The Forest is basic, so Blood Moon leaves it a Forest, and Life and Limb still
        // makes it a creature.
        Scenario::new("a basic Forest is a creature under Blood Moon")
            .interaction(&[Card::BloodMoon])
            .battlefield(P0, &[LIFE_AND_LIMB, Card::BloodMoon, Card::Forest])
            .actions(&[ME.creature(Card::Forest, true)]),
        // Under Blood Moon Dryad Arbor is a Mountain and no Forest, so what Life and Limb
        // adds to Forests does not reach it and it taps for {R} alone. Whichever came first,
        // this effect is applied after Blood Moon's (CR 613.8a).
        Scenario::new("Dryad Arbor under Blood Moon is no Forest for it")
            .interaction(&[Card::BloodMoon])
            .battlefield(P0, &[LIFE_AND_LIMB, Card::BloodMoon, Card::DryadArbor])
            .actions(&[ME.creature(Card::DryadArbor, true)]),
        Scenario::new("Blood Moon coming after leaves Dryad Arbor no Forest")
            .interaction(&[Card::BloodMoon])
            .battlefield(P0, &[Card::DryadArbor, LIFE_AND_LIMB, Card::BloodMoon])
            .actions(&[ME.creature(Card::DryadArbor, true)]),
        Scenario::new("Yavimaya's Forests are all creatures under Humility")
            .interaction(&["Yavimaya, Cradle of Growth", "Humility"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Life and Limb",
                    "Humility",
                    "Yavimaya, Cradle of Growth",
                    "Plains",
                    "Swamp",
                ],
            )
            .library(P0, &[Card::Island; 10])
            .battlefield(P1, &["Island"])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: "Plains",
                    creature: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Plains",
                    subtype: Subtype::Forest,
                    has: true,
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: "Swamp",
                    creature: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Swamp",
                    subtype: Subtype::Forest,
                    has: true,
                }),
                Action::assert(Assertion::Creature {
                    player: P1,
                    card: "Island",
                    creature: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P1,
                    card: "Island",
                    subtype: Subtype::Forest,
                    has: true,
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: "Yavimaya, Cradle of Growth",
                    creature: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Yavimaya, Cradle of Growth",
                    subtype: Subtype::Forest,
                    has: true,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Plains",
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Swamp",
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: "Island",
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Yavimaya, Cradle of Growth",
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
                Action::assert(Assertion::Colors {
                    player: P0,
                    zone: Zone::Battlefield,
                    card: "Plains",
                    colors: Colors::GREEN,
                }),
                Action::assert(Assertion::Colors {
                    player: P0,
                    zone: Zone::Battlefield,
                    card: "Swamp",
                    colors: Colors::GREEN,
                }),
                Action::assert(Assertion::Colors {
                    player: P1,
                    zone: Zone::Battlefield,
                    card: "Island",
                    colors: Colors::GREEN,
                }),
                Action::assert(Assertion::Colors {
                    player: P0,
                    zone: Zone::Battlefield,
                    card: "Yavimaya, Cradle of Growth",
                    colors: Colors::GREEN,
                }),
            ]),
    ];
}
