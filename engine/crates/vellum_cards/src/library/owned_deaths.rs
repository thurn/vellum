//! "Whenever another creature you own dies", which asks who owns the creature and not who
//! controlled it ([CR 108.3]): "The owner of a card in the game is the player who started the game
//! with it in their deck." Its effect returns the card unless one opponent, chosen as the ability
//! goes on the stack, pays life as it resolves ([CR 118.12a]): "[Do something] unless [a player
//! does something else]."
//!
//! [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
//! [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::library::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const ATHREOS: &str = names::ATHREOS_GOD_OF_PASSAGE;
const BOLT: &str = names::LIGHTNING_BOLT;
const STEAL: &str = names::CONTROL_MAGIC;
const SAMBAR: &str = props::VANILLA.card;
const OBLITERATOR: &str = names::PHYREXIAN_OBLITERATOR;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;

/// Deaths under Athreos, God of Passage, and the devotion that makes it a creature.
const OWNED_DEATHS: &[Scenario] = &[
    Scenario::new("A creature you own that an opponent stole returns to your hand when it dies")
        .interaction(&[STEAL, BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ATHREOS, SAMBAR, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[names::ISLAND; 4])
        .hand(P1, &[STEAL])
        .actions(&[
            THEM.casts(STEAL),
            Resolve,
            THEM.controls(SAMBAR, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(BOLT),
            ME.targets(SAMBAR),
            Resolve,
            stack(1),
            Resolve,
            THEM.no(),
            THEM.life(20),
            ME.has(Zone::Hand, SAMBAR, 1),
        ]),
    Scenario::new("A creature you stole does not trigger your God when it dies")
        .interaction(&[STEAL, BOLT])
        .battlefield(
            P0,
            &[
                ATHREOS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[STEAL, BOLT])
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            ME.casts(STEAL),
            Resolve,
            ME.controls(SAMBAR, 1),
            ME.casts(BOLT),
            ME.targets(SAMBAR),
            Resolve,
            stack(0),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            THEM.life(20),
        ]),
    Scenario::new("The opponent answers for each of two creatures that die together")
        .interaction(&[names::DAMNATION])
        .battlefield(
            P0,
            &[
                ATHREOS,
                SAMBAR,
                SAMBAR,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[names::DAMNATION])
        .actions(&[
            ME.casts(names::DAMNATION),
            Resolve,
            stack(2),
            Resolve,
            THEM.yes(),
            THEM.life(17),
            ME.has(Zone::Hand, SAMBAR, 0),
            Resolve,
            THEM.no(),
            THEM.life(17),
            ME.has(Zone::Hand, SAMBAR, 1),
            ME.has(Zone::Graveyard, SAMBAR, 1),
        ]),
    Scenario::new("A God that dies with another creature returns that creature and not itself")
        .interaction(&[names::TOXIC_DELUGE, OBLITERATOR])
        .battlefield(
            P0,
            &[
                ATHREOS,
                OBLITERATOR,
                WOLF,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[names::TOXIC_DELUGE])
        .actions(&[
            ME.creature(ATHREOS, true),
            ME.casts(names::TOXIC_DELUGE),
            ME.x(4),
            Resolve,
            ME.has(Zone::Graveyard, ATHREOS, 1),
            stack(1),
            Resolve,
            THEM.no(),
            ME.has(Zone::Hand, WOLF, 1),
            ME.has(Zone::Graveyard, ATHREOS, 1),
            ME.controls(OBLITERATOR, 1),
        ]),
    Scenario::new("The opponent may pay 3 life for a token that can't return")
        .interaction(&[names::RAISE_THE_ALARM, BOLT])
        .battlefield(
            P0,
            &[ATHREOS, names::PLAINS, names::PLAINS, names::MOUNTAIN],
        )
        .hand(P0, &[names::RAISE_THE_ALARM, BOLT])
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            Resolve,
            ME.casts(BOLT),
            ME.targets("Soldier Token"),
            Resolve,
            stack(1),
            Resolve,
            THEM.yes(),
            THEM.life(17),
            ME.controls("Soldier Token", 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("A card that left the graveyard first does not return")
        .interaction(&[names::TORMODS_CRYPT, BOLT])
        .battlefield(P0, &[ATHREOS, SAMBAR, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[names::TORMODS_CRYPT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(SAMBAR),
            Resolve,
            stack(1),
            ME.passes(),
            THEM.activates(names::TORMODS_CRYPT, 0),
            THEM.targets_player(ME),
            Resolve,
            ME.has(Zone::Exile, SAMBAR, 1),
            Resolve,
            THEM.no(),
            ME.has(Zone::Exile, SAMBAR, 1),
            ME.has(Zone::Hand, SAMBAR, 0),
        ]),
    Scenario::new("The seventh symbol makes the God a creature until its permanent is stolen")
        .interaction(&[STEAL, OBLITERATOR])
        .battlefield(P0, &[ATHREOS, OBLITERATOR, names::FOREST, names::PLAINS])
        .hand(P0, &[WOLF])
        .battlefield(P1, &[names::ISLAND; 4])
        .hand(P1, &[STEAL])
        .actions(&[
            ME.creature(ATHREOS, false),
            ME.casts(WOLF),
            Resolve,
            ME.creature(ATHREOS, true),
            ME.pt(ATHREOS, 5, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STEAL),
            THEM.targets(WOLF),
            Resolve,
            THEM.controls(WOLF, 1),
            ME.controls(ATHREOS, 1),
            ME.creature(ATHREOS, false),
        ]),
    POD.titled("Only the opponent that was targeted may pay for the creature")
        .interaction(&[BOLT, ADELINE, URZA, REKI])
        .battlefield(P0, &[ATHREOS, SAMBAR, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            Player(P0).casts(BOLT),
            Player(P0).targets(SAMBAR),
            Resolve,
            Player(P0).targets_player(Player(P2)),
            stack(1),
            Resolve,
            Player(P2).yes(),
            Player(P1).life(40),
            Player(P2).life(37),
            Player(P0).has(Zone::Graveyard, SAMBAR, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ATHREOS, OWNED_DEATHS)];
