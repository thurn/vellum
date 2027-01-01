//! Ways to cast an instant or sorcery card from a graveyard that a permanent or an emblem gives: once on
//! each of your turns, with the spell exiled afterwards ([CR 601.3], [CR 614.1a]), and retrace from an
//! emblem ([CR 702.81a], [CR 114.4]).
//!
//! [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//! [CR 702.81a]: https://yawgatog.com/resources/magic-rules/#R70281a

use vellum_card::{Castings, FaceIx, Seat};
use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const KESS: &str = names::KESS_DISSIDENT_MAGE;
const WRENN: &str = names::WRENN_AND_SIX;
/// A sorcery that asks nothing: draw two cards and lose 2 life.
const WHISPER: &str = names::NIGHTS_WHISPER;
const OPT: &str = names::OPT;
const BOLT: &str = names::LIGHTNING_BOLT;
const RITES: &str = names::VILLAGE_RITES;
const UNSUMMON: &str = names::UNSUMMON;
const MUSE: &str = names::WHISPERS_OF_THE_MUSE;
const THINK_TWICE: &str = names::THINK_TWICE;
const SNUFF_OUT: &str = names::SNUFF_OUT;
const BLAZE: &str = names::BLAZE;
const ELK: &str = props::VANILLA.card;
/// A creature that costs {0}, which no lack of mana keeps from being cast.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const COUNTERSPELL: &str = props::INSTANT.card;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Player 0 casts `card` from their graveyard or hand for `costs`.
const fn casts_for(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Player 0 casts `card` with the retrace an emblem gives it.
const fn retraces(card: &'static str) -> Action {
    casts_for(card, Castings::NONE.with_retrace())
}

/// Whether `player` is offered a cast of `card` from a graveyard.
const fn castable(player: Seat, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player,
        zone: Zone::Graveyard,
        card,
        available,
    })
}

const ONCE_THEN_EXILED: &[Scenario] = &[
    Scenario::new("Kess casts one sorcery a turn from the graveyard and exiles it")
        .interaction(&[WHISPER])
        // Kess can't attack yet, so nothing is asked on the way to the next turn.
        .permanents(P0, &[Permanent::new(KESS).sick()])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[WHISPER, WHISPER])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(WHISPER),
            ME.tapped(SWAMP, 2),
            Resolve,
            ME.life(18),
            ME.has(Zone::Exile, WHISPER, 1),
            ME.has(Zone::Graveyard, WHISPER, 1),
            // The mana is there, and the permission is used until the next turn of player 0.
            castable(P0, WHISPER, false),
            advance_to(3, TurnStep::PrecombatMain),
            castable(P0, WHISPER, true),
        ]),
    Scenario::new(
        "A spell Kess let be cast is exiled when it is countered, and the turn's cast is used",
    )
    .interaction(&[WHISPER])
    .battlefield(P0, &[KESS, SWAMP, SWAMP, SWAMP, SWAMP])
    .graveyard(P0, &[WHISPER, WHISPER])
    .hand(P0, &[ISLAND])
    .hand(P1, &[COUNTERSPELL])
    .battlefield(P1, &[ISLAND, ISLAND])
    .actions(&[
        ME.casts(WHISPER),
        THEM.casts(COUNTERSPELL),
        ME.life(20),
        ME.has(Zone::Exile, WHISPER, 1),
        castable(P0, WHISPER, false),
    ]),
    // The Unsummon is exiled though Kess has left, and the Kess that returns is a new object
    // (CR 400.7) whose permission is unused.
    Scenario::new("A spell is exiled after Kess leaves, and a new Kess allows another")
        .interaction(&[UNSUMMON, WHISPER])
        .battlefield(
            P0,
            &[
                KESS, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN,
            ],
        )
        .graveyard(P0, &[UNSUMMON, WHISPER])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            // Kess is the only creature to target, and nobody can respond.
            ME.casts(UNSUMMON),
            ME.has(Zone::Hand, KESS, 1),
            ME.has(Zone::Exile, UNSUMMON, 1),
            castable(P0, WHISPER, false),
            ME.casts(KESS),
            Resolve,
            castable(P0, WHISPER, true),
        ]),
    Scenario::new("Kess is sacrificed to pay for the spell, which is exiled all the same")
        .interaction(&[RITES])
        .battlefield(P0, &[KESS, SWAMP])
        .graveyard(P0, &[RITES])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.casts(RITES),
            ME.has(Zone::Graveyard, KESS, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.has(Zone::Exile, RITES, 1),
        ]),
    Scenario::new("A spell with X that Kess let be cast is exiled")
        .interaction(&[BLAZE])
        .battlefield(P0, &[KESS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[BLAZE, BLAZE])
        .actions(&[
            ME.casts(BLAZE),
            ME.x(2),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.has(Zone::Exile, BLAZE, 1),
            castable(P0, BLAZE, false),
        ]),
    // Buyback and Kess each replace the spell's move to the graveyard, so its controller chooses
    // one (CR 616.1).
    Scenario::new("A spell with buyback that Kess let be cast returns to hand")
        .interaction(&[MUSE])
        .battlefield(
            P0,
            &[KESS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .graveyard(P0, &[MUSE])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            casts_for(MUSE, Castings::only(0)),
            Resolve,
            ME.picks(MUSE),
            ME.has(Zone::Hand, MUSE, 1),
            ME.has(Zone::Exile, MUSE, 0),
            // Cast from hand it is a new object, which Kess's permission says nothing of.
            ME.casts(MUSE),
            Resolve,
            ME.has(Zone::Graveyard, MUSE, 1),
        ]),
    Scenario::new("A spell with buyback that Kess let be cast is exiled if Kess is chosen")
        .interaction(&[MUSE])
        .battlefield(P0, &[KESS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[MUSE])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            casts_for(MUSE, Castings::only(0)),
            Resolve,
            ME.picks(KESS),
            ME.has(Zone::Exile, MUSE, 1),
            ME.has(Zone::Hand, MUSE, 0),
        ]),
    Scenario::new("A spell cast through Kess may be paid for with its alternative cost")
        .interaction(&[SNUFF_OUT])
        .battlefield(P0, &[KESS, SWAMP])
        .graveyard(P0, &[SNUFF_OUT])
        .hand(P0, &[ISLAND])
        .battlefield(P1, &[ELK])
        .actions(&[
            casts_for(SNUFF_OUT, Castings::only(0)),
            // The Elk is the only creature that is not black.
            ME.life(16),
            THEM.has(Zone::Graveyard, ELK, 1),
            ME.has(Zone::Exile, SNUFF_OUT, 1),
        ]),
    Scenario::new("A flashback leaves Kess's cast of the turn unused")
        .interaction(&[THINK_TWICE, OPT])
        .battlefield(P0, &[KESS, ISLAND, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[THINK_TWICE, OPT])
        .library(P0, &[ISLAND; 6])
        .actions(&[
            casts_for(THINK_TWICE, Castings::only(0)),
            Resolve,
            ME.has(Zone::Exile, THINK_TWICE, 1),
            castable(P0, OPT, true),
        ]),
    Scenario::new("A spell cast from hand beside Kess goes to the graveyard and may be cast again")
        .interaction(&[WHISPER])
        .battlefield(P0, &[KESS, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[WHISPER])
        .library(P0, &[ISLAND; 6])
        .actions(&[
            ME.casts(WHISPER),
            Resolve,
            ME.has(Zone::Graveyard, WHISPER, 1),
            ME.casts(WHISPER),
            Resolve,
            ME.has(Zone::Exile, WHISPER, 1),
            ME.life(16),
        ]),
    Scenario::new("Kess lets nothing be cast on another player's turn")
        .interaction(&[OPT, WHISPER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[KESS, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[COUNTERSPELL])
        .graveyard(P0, &[OPT])
        .hand(P1, &[WHISPER])
        .battlefield(P1, &[SWAMP, SWAMP])
        .actions(&[THEM.casts(WHISPER), castable(P0, OPT, false)]),
    Scenario::new("Kess lets no card in an opponent's graveyard be cast")
        .interaction(&[OPT, BOLT])
        .battlefield(P0, &[KESS, ISLAND, MOUNTAIN])
        .graveyard(P0, &[OPT])
        .graveyard(P1, &[BOLT])
        .actions(&[castable(P0, OPT, true), castable(P0, BOLT, false)]),
    Scenario::new("A sorcery is cast from the graveyard with Kess only when a sorcery could be")
        .interaction(&[OPT, WHISPER])
        .battlefield(P0, &[KESS, ISLAND, SWAMP, SWAMP])
        .graveyard(P0, &[OPT, WHISPER])
        .actions(&[
            castable(P0, WHISPER, true),
            advance_to(1, TurnStep::BeginningOfCombat),
            castable(P0, OPT, true),
            castable(P0, WHISPER, false),
        ]),
    Scenario::new("Kess asks for the spell's whole cost and lets no creature card be cast")
        .interaction(&[WHISPER])
        .battlefield(P0, &[KESS, SWAMP])
        .permanents(P0, &[Permanent::new(ISLAND).tapped()])
        .hand(P0, &[ISLAND])
        .graveyard(P0, &[WHISPER, THOPTER])
        .actions(&[castable(P0, WHISPER, false), castable(P0, THOPTER, false)]),
];

const SEVEN: &[Permanent] = &[Permanent::new(WRENN).counters(CounterKind::Loyalty, 7)];

const EMBLEM_RETRACE: &[Scenario] = &[
    // Wrenn and Six is gone by the time the emblem gives the card retrace. The card returns to the
    // graveyard as a new object, which has retrace too.
    Scenario::new("Wrenn and Six's emblem lets one sorcery be retraced twice")
        .interaction(&[WHISPER])
        .permanents(P0, SEVEN)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[WHISPER, THOPTER])
        .hand(P0, &[MOUNTAIN, MOUNTAIN])
        .library(P0, &[ELK; 5])
        .actions(&[
            castable(P0, WHISPER, false),
            ME.activates(WRENN, 2),
            Resolve,
            ME.has(Zone::Graveyard, WRENN, 1),
            castable(P0, THOPTER, false),
            retraces(WHISPER),
            ME.has(Zone::Graveyard, MOUNTAIN, 1),
            ME.tapped(SWAMP, 2),
            Resolve,
            ME.life(18),
            ME.has(Zone::Graveyard, WHISPER, 1),
            retraces(WHISPER),
            Resolve,
            ME.life(16),
            ME.has(Zone::Graveyard, WHISPER, 1),
            ME.has(Zone::Graveyard, MOUNTAIN, 2),
        ]),
    Scenario::new("A spell retraced from Wrenn and Six's emblem returns when it is countered")
        .interaction(&[WHISPER])
        .permanents(P0, SEVEN)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[WHISPER])
        .hand(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(WRENN, 2),
            Resolve,
            retraces(WHISPER),
            THEM.casts(COUNTERSPELL),
            ME.life(20),
            ME.has(Zone::Graveyard, WHISPER, 1),
            retraces(WHISPER),
            Resolve,
            ME.life(18),
        ]),
    Scenario::new("Retrace from Wrenn and Six's emblem needs a land card in hand")
        .interaction(&[BOLT])
        .permanents(P0, SEVEN)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[BOLT])
        .hand(P0, &[ELK])
        .actions(&[ME.activates(WRENN, 2), Resolve, castable(P0, BOLT, false)]),
    Scenario::new("Wrenn and Six's emblem works on another player's turn, for its owner alone")
        .interaction(&[BOLT, OPT])
        .permanents(P0, SEVEN)
        .battlefield(P0, &[MOUNTAIN, ISLAND])
        .graveyard(P0, &[BOLT])
        .hand(P0, &[SWAMP])
        .battlefield(P1, &[MOUNTAIN, ISLAND])
        .graveyard(P1, &[OPT])
        .hand(P1, &[SWAMP])
        .library(P0, &[ELK; 3])
        .library(P1, &[ELK; 3])
        .actions(&[
            ME.activates(WRENN, 2),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            castable(P1, OPT, false),
            THEM.passes(),
            castable(P0, OPT, false),
            retraces(BOLT),
            ME.targets_player(THEM),
            THEM.life(17),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
    // Retrace does not exile the card, so Kess's cast of the turn is still to be used on it.
    Scenario::new("A retraced spell uses no permission of Kess's and is not exiled")
        .interaction(&[WHISPER, KESS])
        .permanents(P0, SEVEN)
        .battlefield(P0, &[KESS, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[WHISPER])
        .hand(P0, &[MOUNTAIN])
        .library(P0, &[ELK; 5])
        .actions(&[
            ME.activates(WRENN, 2),
            Resolve,
            retraces(WHISPER),
            Resolve,
            ME.has(Zone::Graveyard, WHISPER, 1),
            ME.has(Zone::Exile, WHISPER, 0),
            ME.casts(WHISPER),
            Resolve,
            ME.has(Zone::Exile, WHISPER, 1),
        ]),
];

/// Neither opponent's cards have retrace, for the emblem's owner or for the opponent.
const EMBLEM_AMONG_THREE: &[Scenario] = &[POD
    .titled("Wrenn and Six's emblem gives retrace to its owner's cards among three players")
    .interaction(&[BOLT, OPT, WHISPER, ADELINE, URZA, REKI])
    .permanents(P0, SEVEN)
    .battlefield(P0, &[MOUNTAIN, ISLAND, SWAMP, SWAMP])
    .hand(P0, &[SWAMP])
    .graveyard(P0, &[BOLT])
    .graveyard(P1, &[OPT])
    .graveyard(P2, &[WHISPER])
    .actions(&[
        ME.activates(WRENN, 2),
        Resolve,
        castable(P0, OPT, false),
        castable(P0, WHISPER, false),
        retraces(BOLT),
        ME.targets_player(Player(P2)),
        Resolve,
        Player(P2).life(37),
        Player(P1).life(40),
        ME.has(Zone::Graveyard, BOLT, 1),
    ])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KESS, ONCE_THEN_EXILED),
    (WRENN, EMBLEM_RETRACE),
    (WRENN, EMBLEM_AMONG_THREE),
];
