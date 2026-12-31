//! What a player did with cards in a graveyard this turn, the life paid as a permanent entered, and
//! +1/+1 counters given to one spell as its caster's trigger resolves.

use vellum_card::{Castings, CounterKind, FaceIx, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names::{
    CLOUDSHIFT, COUNTERSPELL, CRAW_GIANT, CRAW_WURM, DISENCHANT, FERAL_HYDRA, FOREST,
    GHOSTLY_FLICKER, GRIZZLED_OUTRIDER, ISLAND, JACK_O_LANTERN, LABORATORY_DRUDGE, LAVA_DART,
    MOUNTAIN, PHYREXIAN_PROCESSOR, PLAINS, REASSEMBLING_SKELETON, RUNADI_BEHEMOTH_CALLER,
    SCULPTING_STEEL, STREET_WRAITH, SWAMP, ZOMBIFY,
};
use crate::props;

const GREEN: &str = props::GREEN_CREATURE.card;
const MINION: &str = "Phyrexian Minion Token";

/// Lava Dart cast for its flashback cost, sacrificing a Mountain.
const FLASHBACK: Action = Action::Cast {
    player: P0,
    card: LAVA_DART,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

// It is after combat, so nobody is asked to attack with the Drudge.
const DRUDGE: Scenario = Scenario::setup()
    .at(1, P0, TurnStep::PostcombatMain)
    .library(P0, &[ISLAND; 6])
    .library(P1, &[ISLAND; 6]);

/// "Draw a card if you've cast a spell from a graveyard or activated an ability of a card in a
/// graveyard this turn."
const GRAVEYARD_ACTIVITY: &[Scenario] = &[
    DRUDGE
        .titled("Laboratory Drudge draws after a spell is cast from a graveyard")
        .interaction(&[LAVA_DART])
        .battlefield(P0, &[LABORATORY_DRUDGE, MOUNTAIN])
        .graveyard(P0, &[LAVA_DART])
        .actions(&[
            FLASHBACK,
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::End),
            ME.has_cards(Zone::Hand, 0),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    DRUDGE
        .titled("Laboratory Drudge draws for a graveyard spell that was countered")
        .interaction(&[LAVA_DART])
        .battlefield(P0, &[LABORATORY_DRUDGE, MOUNTAIN])
        .battlefield(P1, &[ISLAND, ISLAND])
        .graveyard(P0, &[LAVA_DART])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            FLASHBACK,
            ME.targets_player(THEM),
            THEM.casts(COUNTERSPELL),
            THEM.life(20),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    DRUDGE
        .titled("Laboratory Drudge draws nothing for a spell cast from hand")
        .interaction(&[LAVA_DART])
        .battlefield(P0, &[LABORATORY_DRUDGE, MOUNTAIN])
        .hand(P0, &[LAVA_DART])
        .actions(&[
            ME.casts(LAVA_DART),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
        ]),
    DRUDGE
        .titled("Laboratory Drudge draws after an ability of a card in a graveyard is activated")
        .interaction(&[REASSEMBLING_SKELETON])
        .battlefield(P0, &[LABORATORY_DRUDGE, SWAMP, SWAMP])
        .graveyard(P0, &[REASSEMBLING_SKELETON])
        .actions(&[
            ME.activates(REASSEMBLING_SKELETON, 0),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    // The Wraith is cycled from the hand, so its own draw is the only one.
    DRUDGE
        .titled("Laboratory Drudge draws nothing for an ability activated from hand")
        .interaction(&[STREET_WRAITH])
        .battlefield(P0, &[LABORATORY_DRUDGE])
        .hand(P0, &[STREET_WRAITH])
        .actions(&[
            ME.activates(STREET_WRAITH, 0),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    DRUDGE
        .titled(
            "Laboratory Drudge draws at the end of an opponent's turn for that turn's activation",
        )
        .interaction(&[REASSEMBLING_SKELETON])
        .battlefield(P0, &[LABORATORY_DRUDGE, SWAMP, SWAMP])
        .graveyard(P0, &[REASSEMBLING_SKELETON])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.activates(REASSEMBLING_SKELETON, 0),
            advance_to(2, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    DRUDGE
        .titled("Laboratory Drudge draws nothing for an opponent's graveyard ability")
        .interaction(&[REASSEMBLING_SKELETON])
        .battlefield(P0, &[LABORATORY_DRUDGE])
        .battlefield(P1, &[SWAMP, SWAMP])
        .graveyard(P1, &[REASSEMBLING_SKELETON])
        .actions(&[
            THEM.activates(REASSEMBLING_SKELETON, 0),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
        ]),
    DRUDGE
        .titled("Laboratory Drudge draws after a mana ability of a card in a graveyard")
        .interaction(&[JACK_O_LANTERN])
        .battlefield(P0, &[LABORATORY_DRUDGE, ISLAND, ISLAND])
        .graveyard(P0, &[JACK_O_LANTERN])
        .hand(P0, &[GREEN])
        .actions(&[
            ME.casts(GREEN),
            ME.has(Zone::Exile, JACK_O_LANTERN, 1),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

const fn pays(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

/// "As this artifact enters, pay any amount of life" and "where X is the life paid as this artifact
/// entered".
const ENTRY_LIFE: &[Scenario] = &[
    Scenario::new("Phyrexian Processor makes a token of the life paid as it entered")
        .battlefield(P0, &[SWAMP; 8])
        .hand(P0, &[PHYREXIAN_PROCESSOR])
        .actions(&[
            ME.casts(PHYREXIAN_PROCESSOR),
            Resolve,
            pays(3),
            ME.life(17),
            ME.activates(PHYREXIAN_PROCESSOR, 1),
            Resolve,
            ME.token_pt(MINION, 3, 3),
            ME.life(17),
        ]),
    Scenario::new("Phyrexian Processor for which no life was paid makes a 0/0 that dies")
        .battlefield(P0, &[SWAMP; 8])
        .hand(P0, &[PHYREXIAN_PROCESSOR])
        .actions(&[
            ME.casts(PHYREXIAN_PROCESSOR),
            Resolve,
            pays(0),
            ME.life(20),
            ME.activates(PHYREXIAN_PROCESSOR, 1),
            Resolve,
            ME.controls(MINION, 0),
        ]),
    Scenario::new("Phyrexian Processor destroyed in response still says the life paid")
        .interaction(&[DISENCHANT])
        .battlefield(P0, &[SWAMP; 8])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P0, &[PHYREXIAN_PROCESSOR])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            ME.casts(PHYREXIAN_PROCESSOR),
            Resolve,
            pays(4),
            ME.activates(PHYREXIAN_PROCESSOR, 1),
            THEM.casts(DISENCHANT),
            ME.has(Zone::Graveyard, PHYREXIAN_PROCESSOR, 1),
            Resolve,
            ME.token_pt(MINION, 4, 4),
        ]),
    Scenario::new("Phyrexian Processor countered on the stack costs no life")
        .battlefield(P0, &[SWAMP; 4])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[PHYREXIAN_PROCESSOR])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(PHYREXIAN_PROCESSOR),
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, PHYREXIAN_PROCESSOR, 1),
            ME.life(20),
        ]),
    // The permanent that returns is a new object, whose controller pays again.
    Scenario::new("A blinked Phyrexian Processor counts only the life paid as it returned")
        .interaction(&[GHOSTLY_FLICKER])
        .battlefield(P0, &[ISLAND; 11])
        .hand(P0, &[PHYREXIAN_PROCESSOR, GHOSTLY_FLICKER])
        .actions(&[
            ME.casts(PHYREXIAN_PROCESSOR),
            Resolve,
            pays(3),
            ME.casts(GHOSTLY_FLICKER),
            ME.targets(PHYREXIAN_PROCESSOR),
            ME.targets(ISLAND),
            Resolve,
            pays(2),
            ME.life(15),
            ME.activates(PHYREXIAN_PROCESSOR, 1),
            Resolve,
            ME.token_pt(MINION, 2, 2),
        ]),
    // The life paid is no copiable value, and a permanent that enters as a copy asks for its own.
    Scenario::new("Sculpting Steel that copies Phyrexian Processor pays life of its own")
        .interaction(&[SCULPTING_STEEL])
        .battlefield(P0, &[ISLAND; 11])
        .hand(P0, &[PHYREXIAN_PROCESSOR, SCULPTING_STEEL])
        .actions(&[
            ME.casts(PHYREXIAN_PROCESSOR),
            Resolve,
            pays(3),
            ME.casts(SCULPTING_STEEL),
            Resolve,
            ME.picks_up_to(PHYREXIAN_PROCESSOR),
            pays(5),
            ME.life(12),
        ]),
];

/// "That creature enters with X additional +1/+1 counters on it, where X is its mana value minus
/// 4", and haste for three or more.
const COUNTERS_FOR_ONE_SPELL: &[Scenario] = &[
    // Six Forests are one short of Craw Giant, so Runadi is tapped for mana and cannot attack.
    Scenario::new("Runadi gives a spell of mana value 7 three counters, and it has haste")
        .interaction(&[CRAW_GIANT])
        .battlefield(
            P0,
            &[
                RUNADI_BEHEMOTH_CALLER,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .hand(P0, &[CRAW_GIANT])
        .actions(&[
            ME.casts(CRAW_GIANT),
            Resolve,
            Resolve,
            ME.counters(CRAW_GIANT, CounterKind::PlusOne, 3),
            ME.pt(CRAW_GIANT, 9, 7),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CRAW_GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(11),
        ]),
    Scenario::new("Runadi gives a spell of mana value 5 one counter and no haste")
        .battlefield(
            P0,
            &[
                RUNADI_BEHEMOTH_CALLER,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .hand(P0, &[GRIZZLED_OUTRIDER])
        .actions(&[
            ME.casts(GRIZZLED_OUTRIDER),
            Resolve,
            Resolve,
            ME.counters(GRIZZLED_OUTRIDER, CounterKind::PlusOne, 1),
            ME.pt(GRIZZLED_OUTRIDER, 6, 6),
        ]),
    // Two counters are too few for haste, so only the other creature may attack.
    // Runadi was tapped for mana.
    Scenario::new("Runadi gives a spell of mana value 6 two counters and no haste")
        .battlefield(
            P0,
            &[
                RUNADI_BEHEMOTH_CALLER,
                GREEN,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .hand(P0, &[CRAW_WURM])
        .actions(&[
            ME.casts(CRAW_WURM),
            Resolve,
            Resolve,
            ME.counters(CRAW_WURM, CounterKind::PlusOne, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 2),
            ME.done_attacking(),
        ]),
    // X counts as the number announced while the spell is on the stack.
    Scenario::new("Runadi counts the X of a spell in its mana value")
        .interaction(&[FERAL_HYDRA])
        .battlefield(
            P0,
            &[
                RUNADI_BEHEMOTH_CALLER,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .hand(P0, &[FERAL_HYDRA])
        .actions(&[
            ME.casts(FERAL_HYDRA),
            ME.x(4),
            Resolve,
            Resolve,
            ME.counters(FERAL_HYDRA, CounterKind::PlusOne, 5),
        ]),
    // Nobody can respond after Counterspell, so it resolves at once. The counters were for the spell
    // that was countered, not for the card.
    Scenario::new("Runadi gives nothing to a countered creature that is reanimated")
        .interaction(&[ZOMBIFY])
        .battlefield(
            P0,
            &[
                RUNADI_BEHEMOTH_CALLER,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
            ],
        )
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[GRIZZLED_OUTRIDER, ZOMBIFY])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(GRIZZLED_OUTRIDER),
            Resolve,
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, GRIZZLED_OUTRIDER, 1),
            ME.casts(ZOMBIFY),
            Resolve,
            ME.counters(GRIZZLED_OUTRIDER, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Runadi's counters are lost with a creature that is blinked")
        .interaction(&[CLOUDSHIFT])
        .battlefield(
            P0,
            &[
                RUNADI_BEHEMOTH_CALLER,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                PLAINS,
            ],
        )
        .hand(P0, &[GRIZZLED_OUTRIDER, CLOUDSHIFT])
        .actions(&[
            ME.casts(GRIZZLED_OUTRIDER),
            Resolve,
            Resolve,
            ME.counters(GRIZZLED_OUTRIDER, CounterKind::PlusOne, 1),
            ME.casts(CLOUDSHIFT),
            ME.targets(GRIZZLED_OUTRIDER),
            Resolve,
            ME.counters(GRIZZLED_OUTRIDER, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Runadi taps for green mana")
        .battlefield(P0, &[RUNADI_BEHEMOTH_CALLER])
        .hand(P0, &[FOREST])
        .actions(&[
            ME.activates(RUNADI_BEHEMOTH_CALLER, 2),
            ME.mana(ManaColor::Green, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LABORATORY_DRUDGE, GRAVEYARD_ACTIVITY),
    (PHYREXIAN_PROCESSOR, ENTRY_LIFE),
    (RUNADI_BEHEMOTH_CALLER, COUNTERS_FOR_ONE_SPELL),
];
