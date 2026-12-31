//! Scenarios for targets compared with each other, as each is chosen
//! ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c)) and as the ability
//! resolves ([CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)). The cards say
//! "that share a creature type" and "with total mana value X or less". The second reads an X
//! chosen as an earlier ability resolves
//! ([CR 107.3f](https://yawgatog.com/resources/magic-rules/#R1073f)). Also cards that are chosen
//! with a total as the spell resolves, and are no targets. And Daring Thief's second target, which
//! "shares a card type with" the first
//! ([`vellum_card::TargetSpec::sharing_card_type_with`]).

use vellum_card::{CounterKind, Zone};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Permanent, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const TUNNEL: &str = names::SECRET_TUNNEL;
const SOZIN: &str = names::THE_RISE_OF_SOZIN;
const DIRGE: &str = names::LIVELY_DIRGE;
const FIRE_LORD: &str = "Fire Lord Sozin";
const ELVES: &str = names::LLANOWAR_ELVES;
const VISIONARY: &str = names::ELVISH_VISIONARY;
const COLOSSUS: &str = names::CHAMELEON_COLOSSUS;
const BEARS: &str = props::GREEN_CREATURE.card;
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ORNITHOPTER: &str = props::COLORLESS_CREATURE.card;
const BOUNCE: &str = props::REMOVAL.card;
const INTIMIDATOR: &str = names::BOLDWYR_INTIMIDATOR;
const EARTHBENDING: &str = names::EARTHBENDING_LESSON;
const MAGIC: &str = names::CONTROL_MAGIC;
const BOOMERANG: &str = names::BOOMERANG;
const BURST: &str = names::BURST_OF_ENERGY;
const THIEF: &str = names::DARING_THIEF;
const SEAT: &str = names::SEAT_OF_THE_SYNOD;
const PARADISE: &str = names::ORNITHOPTER_OF_PARADISE;
/// "{1}: Choose a creature type other than Wall. Target creature becomes that type."
const SELECTION: &str = names::UNNATURAL_SELECTION;

/// "Two target creatures you control that share a creature type can't be blocked this turn."
const SHARING: &[Scenario] = &[
    // Grizzly Bears shares a type with neither Elf, so it is never offered, and once Llanowar
    // Elves is chosen the other Elf is the one creature left.
    Scenario::new("Two target creatures that share a creature type leave out one that doesn't")
        .interaction(&[ELVES, VISIONARY])
        .battlefield(
            P0,
            &[
                TUNNEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                ELVES,
                VISIONARY,
                BEARS,
            ],
        )
        .battlefield(P1, &[WATCHWOLF, BEARS])
        .actions(&[
            ME.activates(TUNNEL, 2),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(ELVES),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELVES),
            ME.attacks_with(VISIONARY),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
            ME.controls(ELVES, 1),
            ME.controls(VISIONARY, 1),
        ]),
    // Chameleon Colossus has every creature type, so it goes with either of two creatures that
    // share none.
    Scenario::new("A changeling shares a creature type with every other target")
        .interaction(&[ELVES, COLOSSUS])
        .battlefield(
            P0,
            &[
                TUNNEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                ELVES,
                BEARS,
                COLOSSUS,
            ],
        )
        .battlefield(P1, &[WATCHWOLF])
        .actions(&[
            ME.activates(TUNNEL, 2),
            ME.deciding(DecisionKind::Target, 3),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(COLOSSUS),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(14),
        ]),
    // Unnatural Selection gives each of two creatures a type no card of the game names. The two
    // may be different types, so only the changeling goes with either.
    Scenario::new("A changeling shares a creature type that no card of the game names")
        .interaction(&[SELECTION, COLOSSUS])
        .battlefield(
            P0,
            &[
                TUNNEL,
                SELECTION,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                BEARS,
                WATCHWOLF,
                COLOSSUS,
            ],
        )
        .battlefield(P1, &[WATCHWOLF])
        .actions(&[
            ME.activates(SELECTION, 0),
            ME.targets(BEARS),
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.activates(SELECTION, 0),
            ME.targets(WATCHWOLF),
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.activates(TUNNEL, 2),
            ME.deciding(DecisionKind::Target, 3),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(COLOSSUS),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(14),
        ]),
    // The changeling is chosen first, so it is no longer among the creatures left to choose. Each
    // of the two with a type no card names still shares that type with it.
    Scenario::new("A changeling chosen first leaves a type no card names to choose")
        .interaction(&[SELECTION, COLOSSUS])
        .battlefield(
            P0,
            &[
                TUNNEL,
                SELECTION,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                BEARS,
                WATCHWOLF,
                COLOSSUS,
            ],
        )
        .battlefield(P1, &[WATCHWOLF])
        .actions(&[
            ME.activates(SELECTION, 0),
            ME.targets(BEARS),
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.activates(SELECTION, 0),
            ME.targets(WATCHWOLF),
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.activates(TUNNEL, 2),
            ME.targets(COLOSSUS),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(COLOSSUS),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(14),
        ]),
    Scenario::new("Two creatures that each have a type no card names share none")
        .interaction(&[SELECTION])
        .battlefield(
            P0,
            &[
                TUNNEL,
                SELECTION,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                BEARS,
                WATCHWOLF,
            ],
        )
        .actions(&[
            ME.activates(SELECTION, 0),
            ME.targets(BEARS),
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.activates(SELECTION, 0),
            ME.targets(WATCHWOLF),
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.can_activate(TUNNEL, false),
        ]),
    // The ruling on Secret Tunnel: the other "still can't be blocked this turn as long as it
    // has a creature type that the other card had as it left the battlefield."
    Scenario::new("A target that shared a type with one that left still can't be blocked")
        .interaction(&[ELVES, VISIONARY])
        .battlefield(
            P0,
            &[
                TUNNEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                ELVES,
                VISIONARY,
            ],
        )
        .battlefield(
            P1,
            &[WATCHWOLF, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .hand(P1, &[BOUNCE])
        .actions(&[
            ME.activates(TUNNEL, 2),
            ME.targets(ELVES),
            THEM.casts(BOUNCE),
            THEM.targets(ELVES),
            Resolve,
            ME.has(Zone::Hand, ELVES, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VISIONARY),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(19),
            ME.controls(VISIONARY, 1),
        ]),
    // Boldwyr Intimidator makes Llanowar Elves a Coward in response. The two targets no longer
    // share a type, so both are illegal and either can be blocked.
    Scenario::new("Two targets that no longer share a creature type are both illegal")
        .interaction(&[INTIMIDATOR, ELVES, VISIONARY])
        .battlefield(
            P0,
            &[
                TUNNEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                ELVES,
                VISIONARY,
            ],
        )
        .battlefield(P1, &[INTIMIDATOR, names::MOUNTAIN])
        .actions(&[
            ME.activates(TUNNEL, 2),
            ME.targets(ELVES),
            THEM.activates(INTIMIDATOR, 1),
            THEM.targets(ELVES),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VISIONARY),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, INTIMIDATOR),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
            ME.has(Zone::Graveyard, VISIONARY, 1),
        ]),
    // Earthbend makes the land itself a creature with haste.
    Scenario::new("A land that can't be blocked attacks as a creature past a blocker")
        .interaction(&[EARTHBENDING])
        .battlefield(
            P0,
            &[
                TUNNEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[WATCHWOLF, BEARS])
        .hand(P0, &[EARTHBENDING])
        .actions(&[
            ME.casts(EARTHBENDING),
            ME.targets(TUNNEL),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TUNNEL),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(16),
        ]),
];

/// "You may pay {X}. When you do, put any number of target creature cards with total mana
/// value X or less from that player's graveyard onto the battlefield under your control."
const TOTAL: &[Scenario] = &[
    // X is 4: with the Ornithopter's 0 and one creature's 2, the Colossus's 4 no longer fits.
    Scenario::new("Targets with a total mana value of X or less stop at X")
        .interaction(&[COLOSSUS])
        .permanents(P0, &[Permanent::new(SOZIN).transformed()])
        .battlefield(P0, &[names::SWAMP])
        .graveyard(P1, &[ORNITHOPTER, BEARS, WATCHWOLF, COLOSSUS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FIRE_LORD),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.life(15),
            ME.yes(),
            ME.x(4),
            ME.target_count(3),
            ME.targets(ORNITHOPTER),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(BEARS),
            Resolve,
            ME.controls(ORNITHOPTER, 1),
            ME.controls(BEARS, 1),
            ME.controls(WATCHWOLF, 1),
            THEM.has(Zone::Graveyard, COLOSSUS, 1),
        ]),
    Scenario::new("An X of 0 is paid, and takes a creature card with mana value 0")
        .permanents(P0, &[Permanent::new(SOZIN).transformed()])
        .graveyard(P1, &[ORNITHOPTER, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FIRE_LORD),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.yes(),
            ME.x(0),
            ME.target_count(1),
            Resolve,
            ME.controls(ORNITHOPTER, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("The Saga exiles the cards with the chosen name and no permanent")
        .at(2, P1, TurnStep::PostcombatMain)
        .permanents(P0, &[Permanent::new(SOZIN).counters(CounterKind::Lore, 1)])
        .battlefield(P1, &[BEARS])
        .graveyard(P1, &[BEARS])
        .hand(P1, &[BEARS, BEARS, WATCHWOLF])
        .library(P0, &[names::SWAMP, names::SWAMP])
        .library(P1, &[names::FOREST, names::FOREST, BEARS])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(BEARS),
            ME.picks_up_to(BEARS),
            ME.picks_up_to(BEARS),
            ME.picks_up_to(BEARS),
            ME.picks_up_to(BEARS),
            THEM.has(Zone::Exile, BEARS, 4),
            THEM.has(Zone::Hand, WATCHWOLF, 1),
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("The Saga may exile fewer than four cards with the chosen name")
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(SOZIN).counters(CounterKind::Lore, 1)])
        .hand(P1, &[BEARS, BEARS, BEARS, BEARS, BEARS])
        .library(P0, &[names::SWAMP, names::SWAMP])
        .library(P1, &[names::FOREST, names::FOREST])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(BEARS),
            ME.picks_up_to(BEARS),
            ME.picks_up_to(BEARS),
            ME.done_picking(),
            THEM.has(Zone::Exile, BEARS, 2),
            THEM.has(Zone::Hand, BEARS, 3),
        ]),
    Scenario::new("The Saga exiles nothing when the opponent has no card with the chosen name")
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(SOZIN).counters(CounterKind::Lore, 1)])
        .hand(P1, &[BEARS])
        .library(P0, &[names::SWAMP, names::SWAMP])
        .library(P1, &[names::FOREST, names::FOREST])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names_another_card(),
            THEM.has_cards(Zone::Exile, 0),
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("A stolen Saga returns transformed under the player who controlled it")
        .interaction(&[MAGIC, names::OPALESCENCE])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::OPALESCENCE,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[MAGIC])
        .permanents(P1, &[Permanent::new(SOZIN).counters(CounterKind::Lore, 2)])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(MAGIC),
            Resolve,
            ME.controls(SOZIN, 1),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.controls(FIRE_LORD, 1),
            THEM.controls(FIRE_LORD, 0),
        ]),
];

/// "Return up to two creature cards with total mana value 4 or less from your graveyard to the
/// battlefield." They are no targets: the player picks them as the spell resolves, one at a time,
/// each from those that still fit, and the card the first mode found may be one of them. The {X} of
/// a card in a graveyard is 0.
pub const CHOSEN_TOTAL: &[Scenario] = &[
    Scenario::new("Lively Dirge returns two creature cards whose mana values add up to 4")
        .interaction(&[
            names::DIVINATION,
            names::LLANOWAR_ELVES,
            names::MERFOLK_LOOTER,
        ])
        .battlefield(P0, &[names::SWAMP; 4])
        .hand(P0, &[DIRGE])
        .graveyard(
            P0,
            &[
                props::FLIER.card,
                names::LLANOWAR_ELVES,
                names::MERFOLK_LOOTER,
                names::DIVINATION,
            ],
        )
        .actions(&[
            ME.casts(DIRGE),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.picks_up_to(props::FLIER.card),
            // The Elves alone still fit beside the 3 of the first card, or no more.
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(names::LLANOWAR_ELVES),
            ME.controls(props::FLIER.card, 1),
            ME.controls(names::LLANOWAR_ELVES, 1),
            ME.has(Zone::Graveyard, names::MERFOLK_LOOTER, 1),
        ]),
    Scenario::new("Lively Dirge returns the card it put into the graveyard")
        .interaction(&[names::LLANOWAR_ELVES])
        .battlefield(P0, &[names::SWAMP; 5])
        .hand(P0, &[DIRGE])
        .graveyard(P0, &[names::LLANOWAR_ELVES])
        .library(P0, &[names::HILL_GIANT, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(DIRGE),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.picks(names::HILL_GIANT),
            // Nothing fits beside its 4, so nothing more is asked.
            ME.picks_up_to(names::HILL_GIANT),
            ME.controls(names::HILL_GIANT, 1),
            ME.has(Zone::Graveyard, names::LLANOWAR_ELVES, 1),
        ]),
    Scenario::new("Lively Dirge may return nothing")
        .interaction(&[names::LLANOWAR_ELVES])
        .battlefield(P0, &[names::SWAMP; 4])
        .hand(P0, &[DIRGE])
        .graveyard(P0, &[names::LLANOWAR_ELVES])
        .actions(&[
            ME.casts(DIRGE),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Graveyard, names::LLANOWAR_ELVES, 1),
        ]),
    Scenario::new("Lively Dirge counts the X of a card in a graveyard as 0")
        .interaction(&[names::HANGARBACK_WALKER])
        .battlefield(P0, &[names::SWAMP; 4])
        .hand(P0, &[DIRGE])
        .graveyard(P0, &[names::HANGARBACK_WALKER, names::HILL_GIANT])
        .actions(&[
            ME.casts(DIRGE),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.picks_up_to(names::HILL_GIANT),
            ME.picks_up_to(names::HANGARBACK_WALKER),
            // It returned as a 0/0 and died.
            stack(1),
            Resolve,
            ME.controls(names::HILL_GIANT, 1),
            ME.has(Zone::Graveyard, names::HANGARBACK_WALKER, 1),
        ]),
];

/// P0's Daring Thief is tapped, beside an artifact creature, and P0 can untap it with Burst of Energy.
const TAPPED_THIEF: Scenario = Scenario::new("a tapped Daring Thief")
    .interaction(&[BURST, PARADISE, SEAT])
    .permanents(P0, &[Permanent::new(THIEF).tapped()])
    .battlefield(P0, &[names::PLAINS, PARADISE])
    .hand(P0, &[BURST]);

/// "You may exchange control of target nonland permanent you control and target permanent an
/// opponent controls that shares a card type with it."
const SHARING_WITH_THE_FIRST: &[Scenario] = &[
    // Both of P0's creatures pair with the Bears, and only the artifact creature with the
    // artifact land. The exchange outlasts the turn.
    TAPPED_THIEF
        .titled("Daring Thief trades an artifact creature for an artifact land")
        .battlefield(P1, &[SEAT, BEARS])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(BURST),
            ME.targets(THIEF),
            Resolve,
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(PARADISE),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(SEAT),
            Resolve,
            ME.yes(),
            ME.controls(SEAT, 1),
            THEM.controls(PARADISE, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.controls(SEAT, 1),
            THEM.controls(PARADISE, 1),
            THEM.controls(BEARS, 1),
        ]),
    // Daring Thief is a creature, and shares no card type with the artifact land.
    TAPPED_THIEF
        .titled("Daring Thief offers no first target that has no partner")
        .battlefield(P1, &[SEAT, names::ISLAND])
        .actions(&[
            ME.casts(BURST),
            ME.targets(THIEF),
            Resolve,
            Resolve,
            ME.no(),
            ME.controls(PARADISE, 1),
            THEM.controls(SEAT, 1),
        ]),
    // CR 603.3d: with no pair to choose, the ability is removed from the stack.
    TAPPED_THIEF
        .titled("Daring Thief finds no pair among lands")
        .interaction(&[BURST, PARADISE])
        .battlefield(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(BURST),
            ME.targets(THIEF),
            Resolve,
            stack(0),
            THEM.controls(names::ISLAND, 1),
        ]),
    TAPPED_THIEF
        .titled("Daring Thief ignores another permanent that becomes untapped")
        .interaction(&[BURST, PARADISE])
        .permanents(P0, &[Permanent::new(PARADISE).tapped()])
        .battlefield(P0, &[names::PLAINS, THIEF])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BURST),
            ME.targets(PARADISE),
            Resolve,
            ME.tapped(PARADISE, 0),
            stack(0),
            THEM.controls(BEARS, 1),
        ]),
    // CR 701.12a: "if the entire exchange can't be completed, no part of the exchange occurs."
    TAPPED_THIEF
        .titled("Daring Thief trades nothing once a target has left")
        .interaction(&[BURST, PARADISE, SEAT, BOOMERANG])
        .battlefield(P1, &[SEAT, names::ISLAND, names::ISLAND])
        .hand(P1, &[BOOMERANG])
        .actions(&[
            ME.casts(BURST),
            ME.targets(THIEF),
            Resolve,
            ME.passes(),
            THEM.casts(BOOMERANG),
            THEM.targets(PARADISE),
            Resolve,
            ME.has(Zone::Hand, PARADISE, 1),
            THEM.controls(SEAT, 1),
            ME.controls(SEAT, 0),
        ]),
    // The permanent goes to the opponent who controlled the other one, and to nobody else.
    TAPPED_THIEF
        .titled("Daring Thief trades with the one opponent whose permanent it targets")
        .seats(3)
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[SEAT])
        .actions(&[
            ME.casts(BURST),
            ME.targets(THIEF),
            Resolve,
            ME.targets(PARADISE),
            ME.targets(SEAT),
            Resolve,
            ME.yes(),
            ME.controls(SEAT, 1),
            Player(P2).controls(PARADISE, 1),
            Player(P1).controls(PARADISE, 0),
            Player(P1).controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TUNNEL, SHARING),
    (SOZIN, TOTAL),
    (DIRGE, CHOSEN_TOTAL),
    (THIEF, SHARING_WITH_THE_FIRST),
];
