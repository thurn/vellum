//! Reduced-cost miracle grants ([`vellum_card::Modification::GrantMiracleReduced`]), Treasure
//! mana-spent triggers, and the first spell cast each turn paid with Treasure mana
//! ([`vellum_card::Tally::SpellsPaidFrom`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;
use crate::tokens::TREASURE_TOKEN;

const AMINATOU: &str = names::AMINATOU_VEIL_PIERCER;
const TALENT: &str = names::ALCHEMISTS_TALENT;
const RAIN: &str = names::RAIN_OF_RICHES;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTER: &str = names::COUNTERSPELL;
const THINK: &str = names::THINK_TWICE;
const MUSCLE: &str = names::MUSCLE_SLIVER;
const STRIKING: &str = names::STRIKING_SLIVER;
const CHANGELING: &str = names::CHANGELING_OUTCAST;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;

const AMINATOU_SCENARIOS: &[Scenario] = &[
    // Alchemist's Talent costs {3}{R}; reduced by {4} its miracle cost is {R}, respecting
    // colored mana. Declining the reveal keeps it in hand without casting it.
    Scenario::new("Aminatou reduces an enchantment's miracle cost by 4 generic mana")
        .interaction(&[TALENT, THINK])
        .battlefield(P0, &[AMINATOU, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[THINK])
        .library(P0, &[TALENT, PLAINS])
        .actions(&[
            ME.casts(THINK),
            Resolve,
            ME.yes(),
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, TALENT),
            Resolve,
            ME.controls(TALENT, 1),
            Resolve,
            ME.controls(TREASURE_TOKEN, 2),
        ]),
    Scenario::new("Aminatou miracle reveal is optional and leaves the card in hand when declined")
        .interaction(&[TALENT, THINK])
        .battlefield(P0, &[AMINATOU, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[THINK])
        .library(P0, &[TALENT, PLAINS])
        .actions(&[
            ME.casts(THINK),
            Resolve,
            ME.no(),
            stack(0),
            ME.has(Zone::Hand, TALENT, 1),
            ME.controls(TALENT, 0),
        ]),
    // A non-enchantment drawn first gets no miracle from Aminatou.
    Scenario::new("Aminatou gives miracle only to enchantment cards")
        .interaction(&[BOLT, THINK])
        .battlefield(P0, &[AMINATOU, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[THINK])
        .library(P0, &[BOLT, PLAINS])
        .actions(&[
            ME.casts(THINK),
            Resolve,
            stack(0),
            ME.has(Zone::Hand, BOLT, 1),
        ]),
    // Miracle works on an opponent's turn too, ignoring sorcery timing.
    Scenario::new("Aminatou miracle works on an opponent's turn")
        .interaction(&[TALENT, THINK])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[AMINATOU, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[THINK])
        .library(P0, &[TALENT, PLAINS])
        .actions(&[
            ME.casts(THINK),
            Resolve,
            ME.yes(),
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, TALENT),
            Resolve,
            ME.controls(TALENT, 1),
            Resolve,
            ME.controls(TREASURE_TOKEN, 2),
        ]),
];

const TALENT_SCENARIOS: &[Scenario] = &[
    // Level 2 grants a separate two-mana ability to Treasures you control, letting one Treasure
    // pay for a two-mana spell like Muscle Sliver ({1}{G}).
    Scenario::new("Alchemist's Talent level 2 lets a Treasure add two mana of any one color")
        .interaction(&[MUSCLE])
        .permanents(
            P0,
            &[
                Permanent::new(TALENT),
                Permanent::token(TREASURE_TOKEN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[MUSCLE])
        .actions(&[
            ME.activates(TALENT, 1),
            Resolve,
            ME.casts(MUSCLE),
            Resolve,
            ME.controls(MUSCLE, 1),
            ME.controls(TREASURE_TOKEN, 0),
        ]),
    // Level 3 deals damage equal to the spell's mana value once to each opponent even if the
    // spell is countered before the trigger resolves.
    Scenario::new("Alchemist's Talent level 3 damages each opponent even after the spell leaves")
        .interaction(&[MUSCLE])
        .permanents(
            P0,
            &[
                Permanent::new(TALENT),
                Permanent::token(TREASURE_TOKEN),
                Permanent::new(FOREST),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[MUSCLE])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.activates(TALENT, 1),
            Resolve,
            ME.activates(TALENT, 3),
            Resolve,
            ME.casts(MUSCLE),
            stack(2),
            THEM.casts(COUNTER),
            Resolve,
            ME.has(Zone::Graveyard, MUSCLE, 1),
            THEM.life(18),
        ]),
    // A spell cast without Treasure mana does not trigger level 3.
    Scenario::new("Alchemist's Talent level 3 ignores spells paid only with ordinary mana")
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[
                Permanent::new(TALENT),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(TALENT, 1),
            Resolve,
            ME.activates(TALENT, 3),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
];

const RAIN_SCENARIOS: &[Scenario] = &[
    // Treasure mixed with ordinary mana gives the first Treasure-paid spell cascade; the free
    // spell cast from cascade does not get cascade.
    Scenario::new("Rain of Riches gives cascade to the first Treasure-paid spell, not the free cascaded spell")
        .interaction(&[MUSCLE, STRIKING])
        .permanents(
            P0,
            &[
                Permanent::new(RAIN),
                Permanent::token(TREASURE_TOKEN),
                Permanent::new(FOREST),
            ],
        )
        .hand(P0, &[MUSCLE])
        .library(P0, &[PLAINS, STRIKING, FOREST, ISLAND])
        .actions(&[
            ME.casts(MUSCLE),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRIKING),
            // Striking Sliver was cast for free (no Treasure mana), so it does not cascade.
            stack(2),
            Resolve,
            ME.controls(STRIKING, 1),
            Resolve,
            ME.controls(MUSCLE, 1),
        ]),
    // Countering the first Treasure-paid spell still consumes the first event; a second
    // Treasure-paid spell that turn does not get cascade.
    Scenario::new("Rain of Riches consumes the first Treasure spell even if countered")
        .interaction(&[MUSCLE, STRIKING])
        .permanents(
            P0,
            &[
                Permanent::new(RAIN),
                Permanent::token(TREASURE_TOKEN),
                Permanent::token(TREASURE_TOKEN),
                Permanent::token(TREASURE_TOKEN),
                Permanent::token(TREASURE_TOKEN),
            ],
        )
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[MUSCLE, MUSCLE])
        .hand(P1, &[COUNTER])
        .library(P0, &[PLAINS, STRIKING, FOREST, ISLAND])
        .actions(&[
            ME.casts(MUSCLE),
            stack(2),
            THEM.casts(COUNTER),
            Resolve,
            // First cascade still resolves even though Muscle Sliver was countered.
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRIKING),
            Resolve,
            ME.controls(STRIKING, 1),
            // Second Treasure-paid spell gets no cascade.
            ME.casts(MUSCLE),
            stack(1),
            Resolve,
            ME.controls(MUSCLE, 1),
        ]),
    // Two Rain of Riches grant two separate cascade triggers to the first Treasure-paid spell.
    Scenario::new("Two Rain of Riches grant two instances of cascade")
        .interaction(&[MUSCLE, STRIKING])
        .permanents(
            P0,
            &[
                Permanent::new(RAIN),
                Permanent::new(RAIN),
                Permanent::token(TREASURE_TOKEN),
                Permanent::new(FOREST),
            ],
        )
        .hand(P0, &[MUSCLE])
        .library(P0, &[PLAINS, STRIKING, FOREST, STRIKING, ISLAND])
        .actions(&[
            ME.casts(MUSCLE),
            stack(3),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRIKING),
            Resolve,
            ME.controls(STRIKING, 1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRIKING),
            Resolve,
            ME.controls(STRIKING, 2),
            Resolve,
            ME.controls(MUSCLE, 1),
        ]),
    // A spell cast with only ordinary mana does not consume the first Treasure-paid spell.
    Scenario::new("Ordinary mana does not consume Rain of Riches before a Treasure-paid spell")
        .interaction(&[BOLT, MUSCLE, STRIKING])
        .permanents(
            P0,
            &[
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[BOLT, RAIN, MUSCLE])
        .library(P0, &[PLAINS, STRIKING, FOREST, ISLAND])
        .at(1, P0, TurnStep::PrecombatMain)
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(17),
            ME.casts(RAIN),
            Resolve,
            Resolve,
            ME.controls(RAIN, 1),
            ME.controls(TREASURE_TOKEN, 2),
            ME.casts(MUSCLE),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRIKING),
            Resolve,
            ME.controls(STRIKING, 1),
            Resolve,
            ME.controls(MUSCLE, 1),
        ]),
    // A Treasure-paid spell cast before Rain of Riches enters still counts as the first one.
    Scenario::new("Rain of Riches counts a Treasure-paid spell cast before it entered")
        .interaction(&[CHANGELING, MUSCLE, STRIKING])
        .permanents(
            P0,
            &[
                Permanent::token(TREASURE_TOKEN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[CHANGELING, RAIN, MUSCLE])
        .library(P0, &[PLAINS, STRIKING, FOREST, ISLAND])
        .actions(&[
            // First Treasure-paid spell before Rain of Riches is on the battlefield ({B}).
            ME.casts(CHANGELING),
            Resolve,
            ME.controls(CHANGELING, 1),
            // Now cast Rain of Riches using ordinary Mountains, creating two Treasures.
            ME.casts(RAIN),
            Resolve,
            Resolve,
            ME.controls(RAIN, 1),
            // Second Treasure-paid spell this turn gets no cascade.
            ME.casts(MUSCLE),
            stack(1),
            Resolve,
            ME.controls(MUSCLE, 1),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AMINATOU, AMINATOU_SCENARIOS),
    (TALENT, TALENT_SCENARIOS),
    (RAIN, RAIN_SCENARIOS),
];
