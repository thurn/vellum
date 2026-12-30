// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Dawn {1}{W}{W}
//! Enchantment
//!
//! Lands you control are Plains.
//! Nonland permanents you control are white. The same is true for spells you control and nonland
//! cards you own that aren't on the battlefield.
//! You may spend white mana as though it were mana of any color. You may spend other mana only as
//! though it were colorless mana.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialDawn
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[land(), yours()])),
            condition: None,
            modifications: &[Modification::SetLandTypes(BasicLandTypes::PLAINS)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[nonland(), yours()])),
            condition: None,
            modifications: &[Modification::SetColors(Colors::WHITE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendOnlyAs {
                color: ManaColor::White,
            },
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DAWN: &str = Card::CelestialDawn;
    const PLAINS: &str = Card::Plains;
    const ELVES: &str = Card::LlanowarElves;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // Rulings: Celestial Dawn doesn't change lands off the battlefield, and "nonland cards you
        // own" of the other player keep their colors.
        Scenario::new("your lands are Plains and your other cards white in every zone")
            .interaction(&[ELVES, Card::VolcanicIsland])
            .battlefield(P0, &[DAWN, Card::Swamp, ELVES, Card::VolcanicIsland])
            .battlefield(P1, &[ELVES, Card::Swamp])
            .hand(P0, &[BEARS])
            .graveyard(P0, &[Prop::Instant])
            .graveyard(P1, &[Prop::Instant])
            .actions(&[
                ME.has_subtype(Card::Swamp, Subtype::Plains, true),
                ME.has_subtype(Card::Swamp, Subtype::Swamp, false),
                ME.has_subtype(Card::VolcanicIsland, Subtype::Island, false),
                THEM.has_subtype(Card::Swamp, Subtype::Plains, false),
                ME.colored(Zone::Battlefield, ELVES, Colors::WHITE),
                THEM.colored(Zone::Battlefield, ELVES, Colors::GREEN),
                ME.colored(Zone::Hand, BEARS, Colors::WHITE),
                ME.colored(Zone::Graveyard, Prop::Instant, Colors::WHITE),
            ]),
        // {1}{G} from a Swamp and a Volcanic Island, both Plains now.
        Scenario::new("white mana pays every colored symbol")
            .interaction(&[Card::VolcanicIsland])
            .battlefield(P0, &[DAWN, Card::Swamp, Card::VolcanicIsland])
            .hand(P0, &[BEARS])
            .actions(&[
                ME.casts(BEARS),
                ME.colored(Zone::Stack, BEARS, Colors::WHITE),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
        // A ruling: "Llanowar Elves will produce {G}, for example. However, any colored mana may be
        // spent only on the colorless part of costs." {G} pays no {G}, and does pay {1}.
        Scenario::new("green mana pays generic mana but no green symbol")
            .interaction(&[ELVES])
            .battlefield(P0, &[DAWN, ELVES, PLAINS])
            .hand(P0, &[BEARS])
            .actions(&[
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.tapped(ELVES, 1),
                ME.tapped(PLAINS, 1),
            ]),
        Scenario::new("two green creatures can't pay {1}{G} without white mana")
            .interaction(&[ELVES])
            .battlefield(P0, &[DAWN, ELVES, ELVES])
            .hand(P0, &[BEARS, Prop::ColorlessCreature])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        // Mana that isn't white is spent as though it were colorless, which {C} asks for.
        Scenario::new("green mana pays {C} and white mana doesn't")
            .interaction(&[Card::MatterReshaper, ELVES])
            .battlefield(P0, &[DAWN, ELVES, PLAINS, PLAINS])
            .hand(P0, &[Card::MatterReshaper])
            .actions(&[
                ME.casts(Card::MatterReshaper),
                Resolve,
                ME.controls(Card::MatterReshaper, 1),
                ME.tapped(ELVES, 1),
            ]),
        Scenario::new("three Plains can't pay {2}{C}")
            .interaction(&[Card::MatterReshaper])
            .battlefield(P0, &[DAWN, PLAINS, PLAINS, PLAINS])
            .hand(P0, &[Card::MatterReshaper, Prop::ColorlessCreature])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        Scenario::new("an opponent's Celestial Dawn leaves your own mana as it is")
            .interaction(&[ELVES])
            .battlefield(P0, &[ELVES, ELVES])
            .battlefield(P1, &[DAWN])
            .hand(P0, &[BEARS])
            .actions(&[ME.casts(BEARS), Resolve, ME.controls(BEARS, 1)]),
        // The activation cost of an ability, for the other player: {G} from a Swamp.
        Scenario::new("an opponent's Celestial Dawn lets them activate abilities with white mana")
            .interaction(&[ELVES, Card::RiverBoa])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Swamp, ELVES])
            .battlefield(P1, &[DAWN, DAWN, Card::Swamp, Card::RiverBoa])
            .actions(&[
                THEM.has_subtype(Card::Swamp, Subtype::Plains, true),
                ME.has_subtype(Card::Swamp, Subtype::Plains, false),
                THEM.activates(Card::RiverBoa, 0),
                Resolve,
                THEM.tapped(Card::Swamp, 1),
            ]),
    ];
}
