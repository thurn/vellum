//! Scenarios for mana that does something to the Dragon creature spell it is spent on, mana that
//! can't be spent on spells from the hand, and the colors that Gates could produce ([CR 106.6]):
//! "Some spells or abilities that produce mana restrict how that mana can be spent, have an
//! additional effect that affects the spell or ability that mana is spent on, or create a delayed
//! triggered ability (see rule 603.7a) that triggers when that mana is spent."
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_card::{Castings, CounterKind, FaceIx, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::prelude::{Action, Assertion};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const JADE: &str = names::JADE_ORB_OF_DRAGONKIND;
const LAPIS: &str = names::LAPIS_ORB_OF_DRAGONKIND;
const VHAL: &str = names::VHAL_CANDLEKEEP_RESEARCHER;
const GOND: &str = names::GOND_GATE;
/// A 1/3 Dragon for {3}.
const ENGINE: &str = names::DRAGON_ENGINE;
/// A Dragon for {1}{U}.
const LOOTER: &str = names::DRAGONBORN_LOOTER;
const GUILDGATE: &str = names::GOLGARI_GUILDGATE;
const ELVES: &str = names::LLANOWAR_ELVES;
const PLUS: CounterKind = CounterKind::PlusOne;

/// Whether `player` can cast `card` from their hand now.
const fn can_cast(player: Player, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        card,
        zone: Zone::Hand,
        available,
    })
}

/// "When you spend this mana to cast a Dragon creature spell, it enters with an additional +1/+1
/// counter on it and gains hexproof until your next turn."
const PROTECTED: &[Scenario] = &[
    Scenario::new("Mana of three Jade Orbs gives one Dragon three counters")
        .interaction(&[ENGINE])
        .battlefield(P0, &[JADE, JADE, JADE])
        .hand(P0, &[ENGINE])
        .actions(&[
            ME.casts(ENGINE),
            stack(4),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            ME.counters(ENGINE, PLUS, 3),
            ME.pt(ENGINE, 4, 6),
        ]),
    Scenario::new("A Dragon that Jade Orb's mana paid for has hexproof until its caster's turn")
        .interaction(&[ENGINE, names::MURDER])
        .battlefield(P0, &[JADE, JADE, JADE])
        .hand(P0, &[ENGINE])
        .library(P0, &[names::ISLAND; 3])
        .battlefield(P1, &[names::SWAMP; 3])
        .hand(P1, &[names::MURDER])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(ENGINE),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            can_cast(THEM, names::MURDER, false),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            can_cast(THEM, names::MURDER, true),
        ]),
    // Hexproof is about a permanent (see CR 702.11b), so the Dragon spell can still be a target.
    Scenario::new("A Dragon spell that Jade Orb's mana gave hexproof can still be countered")
        .interaction(&[ENGINE])
        .battlefield(P0, &[JADE, JADE, JADE])
        .hand(P0, &[ENGINE])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(ENGINE),
            Resolve,
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(names::COUNTERSPELL),
            ME.has(Zone::Graveyard, ENGINE, 1),
        ]),
    // A copy was not cast, and no mana was spent on it.
    Scenario::new("A copy of a Dragon that Jade Orb's mana paid for enters with no counter")
        .interaction(&[ENGINE, names::DOUBLE_MAJOR])
        .battlefield(P0, &[JADE, JADE, JADE, names::FOREST, names::ISLAND])
        .hand(P0, &[ENGINE, names::DOUBLE_MAJOR])
        .actions(&[
            ME.casts(ENGINE),
            // Three Orbs pay, which leaves the lands for the copy.
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            ME.tapped(JADE, 3),
            Resolve,
            Resolve,
            Resolve,
            ME.casts(names::DOUBLE_MAJOR),
            Resolve,
            Resolve,
            ME.token_pt(ENGINE, 1, 3),
            Resolve,
            ME.controls(ENGINE, 2),
            ME.pt(ENGINE, 4, 6),
            ME.token_pt(ENGINE, 1, 3),
        ]),
    Scenario::new("A countered Dragon gets nothing from Jade Orb's mana")
        .interaction(&[ENGINE])
        .battlefield(P0, &[JADE, JADE, JADE])
        .hand(P0, &[ENGINE])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(ENGINE),
            THEM.casts(names::COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, ENGINE, 1),
            // The triggers that are left change nothing.
            Resolve,
            Resolve,
            ME.controls(ENGINE, 0),
        ]),
];

/// "When you spend this mana to cast a Dragon creature spell, scry 2."
const SCRIES: &[Scenario] =
    &[
        Scenario::new("Lapis Orb's mana scries for a Dragon spell that is countered")
            .interaction(&[LOOTER])
            .battlefield(P0, &[LAPIS, names::ISLAND])
            .hand(P0, &[LOOTER])
            .library(P0, &[names::PLAINS, names::FOREST, names::MOUNTAIN])
            .battlefield(P1, &[names::ISLAND, names::ISLAND])
            .hand(P1, &[names::COUNTERSPELL])
            .actions(&[
                ME.casts(LOOTER),
                THEM.casts(names::COUNTERSPELL),
                Resolve,
                ME.has(Zone::Graveyard, LOOTER, 1),
                stack(1),
                Resolve,
                ME.picks_up_to(names::PLAINS),
                ME.done_picking(),
                ME.library_top(&[names::FOREST, names::MOUNTAIN, names::PLAINS]),
            ]),
    ];

/// "Add an amount of {C} equal to Vhal's toughness. This mana can't be spent to cast spells from
/// your hand."
const NOT_FROM_THE_HAND: &[Scenario] = &[
    // The land in hand keeps P0's priority a decision.
    Scenario::new("Vhal's mana can't cast a spell from the hand")
        .interaction(&[ENGINE])
        .battlefield(P0, &[VHAL])
        .hand(P0, &[ENGINE, names::ISLAND])
        .actions(&[can_cast(ME, ENGINE, false)]),
    Scenario::new("Vhal's mana pays to cycle a card from the hand")
        .interaction(&[names::MIGRATING_KETRADON])
        .battlefield(P0, &[VHAL])
        .hand(P0, &[names::MIGRATING_KETRADON])
        .actions(&[
            ME.activates(names::MIGRATING_KETRADON, 1),
            ME.tapped(VHAL, 1),
            ME.mana(ManaColor::Colorless, 1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("Vhal's mana casts a spell from the graveyard")
        .interaction(&[names::STRIKE_IT_RICH])
        .battlefield(P0, &[VHAL, names::MOUNTAIN])
        .graveyard(P0, &[names::STRIKE_IT_RICH])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::STRIKE_IT_RICH,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.tapped(VHAL, 1),
            Resolve,
            ME.has(Zone::Exile, names::STRIKE_IT_RICH, 1),
        ]),
];

/// "Gates you control enter untapped." and "Add one mana of any color that a Gate you control
/// could produce."
const GATES: &[Scenario] = &[
    Scenario::new("A Guildgate enters untapped beside Gond Gate")
        .interaction(&[GUILDGATE])
        .battlefield(P0, &[GOND])
        .hand(P0, &[GUILDGATE])
        .actions(&[ME.plays(GUILDGATE), ME.tapped(GUILDGATE, 0)]),
    // A tapped Gate could still produce its colors (see CR 106.7).
    Scenario::new("Gond Gate makes a color of a tapped Guildgate")
        .interaction(&[GUILDGATE, ELVES])
        .battlefield(P0, &[GOND])
        .permanents(P0, &[Permanent::new(GUILDGATE).tapped()])
        .hand(P0, &[ELVES])
        .actions(&[
            ME.casts(ELVES),
            ME.tapped(GOND, 1),
            Resolve,
            ME.controls(ELVES, 1),
        ]),
    // Neither gives the other a color, as each reads only what the other could produce.
    Scenario::new("Two Gond Gates alone make no color")
        .interaction(&[ELVES])
        .battlefield(P0, &[GOND, GOND])
        .hand(P0, &[ELVES, names::ISLAND])
        .actions(&[can_cast(ME, ELVES, false)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (JADE, PROTECTED),
    (LAPIS, SCRIES),
    (VHAL, NOT_FROM_THE_HAND),
    (GOND, GATES),
];
