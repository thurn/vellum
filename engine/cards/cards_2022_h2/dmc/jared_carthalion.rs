// Generated from the card store by `just card header`: notes go below the end marker.
//! Jared Carthalion {W}{U}{B}{R}{G}
//! Legendary Planeswalker — Jared, loyalty 5
//!
//! +1: Create a 3/3 Kavu creature token with trample that's all colors.
//! −3: Choose up to two target creatures. For each of them, put a number of +1/+1 counters on it
//! equal to the number of colors it is.
//! −6: Return target multicolored card from your graveyard to your hand. If that card was all
//! colors, draw a card and create two Treasure tokens.
//! Jared Carthalion can be your commander.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static KAVU: CardDef = Token::KavuToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::JaredCarthalion
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &KAVU, 1)),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
            .effect(&for_each_target(
                0,
                &Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::PlusOne,
                    count: Amount::ColorsOf(target()),
                },
            )),
        Ability::activated(Cost::loyalty(-6))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Whose(&Players::You), Filter::Multicolored]),
            ))
            // "If that card was all colors" is read before the card leaves the graveyard, so it holds
            // for a commander that its owner puts into the command zone instead (CR 903.9b).
            .effect(&if_else(
                Condition::Is(target(), Filter::ColorCount(5)),
                &sequence(&[
                    return_to_hand(target()),
                    draw(you(), 1),
                    create_tokens(you(), &TREASURE, 2),
                ]),
                &return_to_hand(target()),
            )),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&KAVU, &TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JARED: &str = Card::JaredCarthalion;
    const WOLF: &str = Card::Watchwolf;
    const LAND: &str = Card::Island;

    const TABLE: Scenario = Scenario::setup()
        .library(P0, &[LAND; 4])
        .library(P1, &[LAND; 4])
        .battlefield(P0, &[JARED]);

    /// Jared with the loyalty for the last ability.
    const LOYAL: Scenario = TABLE.battlefield(P0, &[]).permanents(
        P0,
        &[Permanent::new(JARED).counters(CounterKind::Loyalty, 7)],
    );

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("Jared counts the colors of each target apart")
            .battlefield(P0, &[JARED, WOLF, Prop::Vanilla])
            .actions(&[
                ME.activates(JARED, 1),
                ME.target_count(2),
                ME.targets(WOLF),
                Resolve,
                ME.counters(WOLF, CounterKind::PlusOne, 2),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
            ]),
        TABLE
            .titled("Jared puts five counters on the token that is all colors")
            .battlefield(P0, &[])
            .permanents(
                P0,
                &[Permanent::new(JARED).counters(CounterKind::Loyalty, 5)],
            )
            .actions(&[
                ME.activates(JARED, 0),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(JARED, 1),
                ME.target_count(1),
                Resolve,
                ME.token_pt("Kavu Token", 8, 8),
                ME.has_loyalty(JARED, 3),
            ]),
        LOYAL
            .titled("a returned card of all colors draws a card and makes two Treasures")
            .graveyard(P0, &[JARED])
            .actions(&[
                ME.activates(JARED, 2),
                Resolve,
                ME.has(Zone::Hand, JARED, 1),
                ME.has_cards(Zone::Hand, 2),
                ME.controls("Treasure Token", 2),
            ]),
        LOYAL
            .titled("a returned card of two colors gives nothing more")
            .graveyard(P0, &[WOLF])
            .actions(&[
                ME.activates(JARED, 2),
                Resolve,
                ME.has(Zone::Hand, WOLF, 1),
                ME.has_cards(Zone::Hand, 1),
                ME.controls("Treasure Token", 0),
            ]),
    ];
}
