// Generated from the card store by `just card header`: notes go below the end marker.
//! Monastery Siege {2}{U}
//! Enchantment
//!
//! As this enchantment enters, choose Khans or Dragons.
//! • Khans — At the beginning of your draw step, draw an additional card, then discard a card.
//! • Dragons — Spells your opponents cast that target you or a permanent you control cost {2} more
//! to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Recipients;

pub static CARD: CardDef = Printed::MonasterySiege
    .anchors(&["Khans", "Dragons"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))
            .anchored(0),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Targets {
                what: &Recipients::Both(you(), permanents(yours())),
                only: false,
            },
            SpellCost::More(2),
        ))
        .anchored(1),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIEGE: &str = Card::MonasterySiege;
    const CREATURE: &str = Prop::Vanilla;
    const TRAIL: &str = Card::ArcTrail;
    const ROD: &str = Card::RodOfRuin;
    const ISLAND: &str = Card::Island;
    const SWAMP: &str = Card::Swamp;
    const PLAINS: &str = Card::Plains;
    const MOUNTAIN: &str = Card::Mountain;

    const DRAGONS: Scenario = Scenario::setup()
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, CREATURE])
        .battlefield(
            P1,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, CREATURE],
        )
        .hand(P0, &[SIEGE])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Monastery Siege with Khans draws another card, then discards one")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
            .hand(P0, &[SIEGE])
            .library(P0, &[PLAINS, SWAMP, ISLAND])
            .library(P1, &[ISLAND; 3])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Khans"),
                advance_to(3, TurnStep::Draw),
                ME.has(Zone::Hand, PLAINS, 1),
                Resolve,
                ME.picks(PLAINS),
                ME.has(Zone::Hand, SWAMP, 1),
                ME.has(Zone::Graveyard, PLAINS, 1),
            ]),
        DRAGONS
            .titled("A spell at you and your creature costs two more, not four")
            .interaction(&[TRAIL])
            .hand(P1, &[TRAIL])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Dragons"),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(TRAIL),
                THEM.targets_player(ME),
                THEM.targets(CREATURE),
                THEM.tapped(MOUNTAIN, 4),
            ]),
        DRAGONS
            .titled("A spell at the opponent's own things costs nothing more")
            .interaction(&[TRAIL])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
            .hand(P1, &[TRAIL])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Dragons"),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(TRAIL),
                THEM.targets_player(THEM),
                THEM.targets(CREATURE),
                THEM.tapped(MOUNTAIN, 2),
            ]),
        DRAGONS
            .titled("Monastery Siege leaves abilities and other targets alone")
            .interaction(&[ROD])
            .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, ROD])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Dragons"),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.activates(ROD, 0),
                THEM.targets_player(ME),
                THEM.tapped(MOUNTAIN, 3),
                Resolve,
                ME.life(19),
            ]),
    ];
}
