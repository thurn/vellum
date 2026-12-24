//! Static abilities that read a library, colors or names: one that applies while a library has no
//! cards ([CR 611.3a]) and skips the draws from it ([CR 614.10]), hexproof from multicolored
//! sources ([CR 702.11d]), a count of color pairs ([CR 105.5]), a creature that creatures without
//! names can't block ([CR 509.1b]) and a cast from the top of a library once each turn
//! ([CR 601.3]).
//!
//! [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a
//! [CR 614.10]: https://yawgatog.com/resources/magic-rules/#R61410
//! [CR 702.11d]: https://yawgatog.com/resources/magic-rules/#R70211d
//! [CR 105.5]: https://yawgatog.com/resources/magic-rules/#R1055
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013

use vellum_card::{FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const CONUNDRUM: &str = names::LIVING_CONUNDRUM;
const NIV: &str = names::NIV_MIZZET_GUILDPACT;
const GADABOUT: &str = names::POMPOUS_GADABOUT;
const PLAYERS: &str = names::ASSEMBLE_THE_PLAYERS;
const BEARS: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A 1/1 for {U}.
const SAILOR: &str = names::SPECTRAL_SAILOR;
/// A 3/1 with morph.
const CRAGHORN: &str = names::BATTERING_CRAGHORN;

/// Whether `player` may cast `card` from `zone` now.
const fn may_cast(player: Player, card: &'static str, zone: Zone, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone,
        card,
        available,
    })
}

/// "As long as there are no cards in your library, this creature has base power and toughness
/// 10/10 and has flying and vigilance."
const EMPTY_LIBRARY: &[Scenario] = &[
    Scenario::new("Living Conundrum grows as its controller's last card is drawn")
        .interaction(&[names::DIVINATION])
        .battlefield(P0, &[CONUNDRUM, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[names::DIVINATION])
        .library(P0, &[PLAINS, SWAMP])
        .actions(&[
            ME.pt(CONUNDRUM, 2, 5),
            ME.casts(names::DIVINATION),
            Resolve,
            ME.has_cards(Zone::Library, 0),
            ME.pt(CONUNDRUM, 10, 10),
        ]),
    Scenario::new("Living Conundrum shrinks as a card returns to its controller's library")
        .interaction(&[names::TIME_EBB])
        .battlefield(P0, &[CONUNDRUM, BEARS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[names::TIME_EBB])
        .library(P0, &[])
        .actions(&[
            ME.pt(CONUNDRUM, 10, 10),
            ME.casts(names::TIME_EBB),
            ME.targets(BEARS),
            Resolve,
            ME.library_top(&[BEARS]),
            ME.pt(CONUNDRUM, 2, 5),
        ]),
    Scenario::new("Living Conundrum ignores an opponent's empty library")
        .battlefield(P0, &[CONUNDRUM])
        .library(P0, &[ISLAND])
        .library(P1, &[])
        .actions(&[ME.pt(CONUNDRUM, 2, 5)]),
    Scenario::new("Living Conundrum flies over a creature and stays untapped")
        .battlefield(P0, &[CONUNDRUM])
        .battlefield(P1, &[BEARS])
        .library(P0, &[])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CONUNDRUM),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(10),
            ME.tapped(CONUNDRUM, 0),
        ]),
];

/// "If you would draw a card while your library has no cards in it, skip that draw instead."
const SKIPPED_DRAWS: &[Scenario] = &[
    Scenario::new("Living Conundrum skips the draws its controller's library has no cards for")
        .interaction(&[names::DIVINATION])
        .battlefield(P0, &[CONUNDRUM, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[names::DIVINATION])
        .library(P0, &[PLAINS])
        .actions(&[
            ME.casts(names::DIVINATION),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.has_cards(Zone::Library, 0),
            ME.controls(CONUNDRUM, 1),
        ]),
    Scenario::new("Living Conundrum's opponent still loses for a draw from an empty library")
        .interaction(&[names::DIVINATION])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[CONUNDRUM])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[names::DIVINATION])
        .library(P1, &[PLAINS])
        .actions(&[
            THEM.casts(names::DIVINATION),
            Resolve,
            vellum_scenario_types::wins(ME),
        ]),
];

/// "Hexproof from multicolored".
const FROM_MULTICOLORED: &[Scenario] = &[
    Scenario::new("Niv-Mizzet can't be the target of an opponent's two-color spell")
        .interaction(&[names::TERMINATE, BOLT])
        .battlefield(P0, &[SWAMP, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::TERMINATE, BOLT])
        .battlefield(P1, &[NIV])
        .actions(&[
            may_cast(ME, names::TERMINATE, Zone::Hand, false),
            ME.casts(BOLT),
            ME.targets(NIV),
            Resolve,
            ME.life(20),
            THEM.controls(NIV, 1),
        ]),
    Scenario::new("Niv-Mizzet can be the target of an opponent's black spell")
        .interaction(&[names::MURDER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::MURDER])
        .battlefield(P1, &[NIV])
        .actions(&[
            ME.casts(names::MURDER),
            Resolve,
            THEM.has(Zone::Graveyard, NIV, 1),
        ]),
    Scenario::new("Niv-Mizzet can be the target of its controller's two-color spell")
        .interaction(&[names::TERMINATE])
        .battlefield(P0, &[NIV, SWAMP, MOUNTAIN])
        .hand(P0, &[names::TERMINATE])
        .actions(&[
            ME.casts(names::TERMINATE),
            Resolve,
            ME.has(Zone::Graveyard, NIV, 1),
        ]),
];

/// "X is the number of different color pairs among permanents you control that are exactly two
/// colors."
const COLOR_PAIRS: &[Scenario] = &[
    // The two green-white Finks are one pair and the blue-black one is another. Niv-Mizzet
    // and the Rhino have more than two colors, the bear has one and the opponent's Ram-Gang isn't
    // its controller's.
    Scenario::new("Niv-Mizzet counts each color pair once and no other permanent")
        .interaction(&[
            names::KITCHEN_FINKS,
            names::BALEFUL_STRIX,
            names::SIEGE_RHINO,
            names::BOGGART_RAM_GANG,
        ])
        .battlefield(
            P0,
            &[
                NIV,
                names::KITCHEN_FINKS,
                names::KITCHEN_FINKS,
                names::BALEFUL_STRIX,
                names::SIEGE_RHINO,
                BEARS,
            ],
        )
        .battlefield(P1, &[names::BOGGART_RAM_GANG])
        .library(P0, &[ISLAND, PLAINS, SWAMP])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(NIV),
            ME.done_attacking(),
            ME.targets_player(THEM),
            ME.targets_player(ME),
            Resolve,
            THEM.life(12),
            ME.has_cards(Zone::Hand, 2),
            ME.life(22),
        ]),
    Scenario::new("Niv-Mizzet with no two-color permanent does nothing")
        .battlefield(P0, &[NIV])
        .library(P0, &[ISLAND, PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(NIV),
            ME.targets_player(THEM),
            ME.targets_player(ME),
            Resolve,
            THEM.life(14),
            ME.has_cards(Zone::Hand, 0),
            ME.life(20),
        ]),
];

/// "This creature can't be blocked by creatures that don't have a name."
const NAMELESS_BLOCKERS: &[Scenario] = &[
    Scenario::new("a face-down creature can't block Pompous Gadabout")
        .interaction(&[CRAGHORN])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[GADABOUT])
        .library(P0, &[ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[CRAGHORN])
        .actions(&[
            THEM.casts_face(CRAGHORN, FaceIx::DOWN),
            Resolve,
            THEM.face_down(CRAGHORN, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GADABOUT),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(16),
        ]),
    Scenario::new("a creature with a name blocks Pompous Gadabout")
        .battlefield(P0, &[GADABOUT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GADABOUT),
            THEM.chooses(vellum_card::DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// "During your turn, this creature has hexproof."
const HEXPROOF_ON_YOUR_TURN: &[Scenario] = &[
    // The instant that needs no creature keeps the opponent's priority a decision.
    Scenario::new("Pompous Gadabout can't be the target of an opponent's spell on its own turn")
        .interaction(&[names::MURDER, BOLT])
        .at(2, P1, TurnStep::Upkeep)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, MOUNTAIN])
        .hand(P0, &[names::MURDER, BOLT])
        .battlefield(P1, &[GADABOUT])
        .library(P1, &[ISLAND])
        .actions(&[may_cast(ME, names::MURDER, Zone::Hand, false)]),
    Scenario::new("Pompous Gadabout can be the target of a spell on its opponent's turn")
        .interaction(&[names::MURDER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::MURDER])
        .battlefield(P1, &[GADABOUT])
        .actions(&[
            ME.casts(names::MURDER),
            Resolve,
            THEM.has(Zone::Graveyard, GADABOUT, 1),
        ]),
];

/// "Once each turn, you may cast a creature spell with power 2 or less from the top of your
/// library."
const ONCE_FROM_THE_TOP: &[Scenario] = &[
    // The instant in hand keeps the player's priority a decision.
    Scenario::new("Assemble the Players casts one creature from the top each turn")
        .interaction(&[SAILOR, BOLT])
        .battlefield(P0, &[PLAYERS, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[SAILOR, SAILOR, ISLAND])
        .actions(&[
            ME.casts(SAILOR),
            Resolve,
            ME.controls(SAILOR, 1),
            ME.library_top(&[SAILOR]),
            may_cast(ME, SAILOR, Zone::Library, false),
        ]),
    Scenario::new("two Assemble the Players cast two creatures in one turn")
        .interaction(&[SAILOR, BOLT])
        .battlefield(P0, &[PLAYERS, PLAYERS, ISLAND, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[SAILOR, SAILOR, SAILOR, ISLAND])
        .actions(&[
            ME.casts(SAILOR),
            Resolve,
            ME.casts(SAILOR),
            Resolve,
            ME.controls(SAILOR, 2),
            may_cast(ME, SAILOR, Zone::Library, false),
        ]),
    Scenario::new("Assemble the Players casts no creature with power 3")
        .interaction(&[names::HILL_GIANT, BOLT])
        .battlefield(P0, &[PLAYERS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[names::HILL_GIANT, ISLAND])
        .actions(&[may_cast(ME, names::HILL_GIANT, Zone::Library, false)]),
    Scenario::new("Assemble the Players casts no spell that is not a creature")
        .interaction(&[BOLT])
        .battlefield(P0, &[PLAYERS, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[BOLT, ISLAND])
        .actions(&[may_cast(ME, BOLT, Zone::Library, false)]),
    Scenario::new("Assemble the Players casts a creature with power 3 face down")
        .interaction(&[CRAGHORN])
        .battlefield(P0, &[PLAYERS, ISLAND, ISLAND, ISLAND])
        .library(P0, &[CRAGHORN, ISLAND])
        .actions(&[
            ME.casts_face(CRAGHORN, FaceIx::DOWN),
            Resolve,
            ME.face_down(CRAGHORN, 1),
        ]),
    // Tarmogoyf's power is 2 with a land and a creature card in the graveyards, and 3 with an
    // instant card too.
    Scenario::new("Assemble the Players casts Tarmogoyf while its power is 2")
        .interaction(&[names::TARMOGOYF])
        .battlefield(P0, &[PLAYERS, FOREST, FOREST])
        .graveyard(P0, &[ISLAND, BEARS])
        .library(P0, &[names::TARMOGOYF, ISLAND])
        .actions(&[
            ME.casts(names::TARMOGOYF),
            Resolve,
            ME.pt(names::TARMOGOYF, 2, 3),
        ]),
    // The Petal makes Tarmogoyf's power 3 as it pays for it, after the permission was used. The
    // Thopter in hand keeps the player's priority a decision.
    Scenario::new("Assemble the Players is used by a creature whose power its costs raise")
        .interaction(&[names::TARMOGOYF, names::LOTUS_PETAL])
        .battlefield(P0, &[PLAYERS, FOREST, names::LOTUS_PETAL])
        .hand(P0, &[names::ORNITHOPTER])
        .graveyard(P0, &[ISLAND, BEARS])
        .library(P0, &[names::TARMOGOYF, names::ORNITHOPTER, ISLAND])
        .actions(&[
            ME.casts(names::TARMOGOYF),
            Resolve,
            ME.pt(names::TARMOGOYF, 3, 4),
            may_cast(ME, names::ORNITHOPTER, Zone::Library, false),
        ]),
    Scenario::new("Assemble the Players casts no Tarmogoyf while its power is 3")
        .interaction(&[names::TARMOGOYF, BOLT])
        .battlefield(P0, &[PLAYERS, FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[BOLT])
        .graveyard(P0, &[ISLAND, BEARS, BOLT])
        .library(P0, &[names::TARMOGOYF, ISLAND])
        .actions(&[may_cast(ME, names::TARMOGOYF, Zone::Library, false)]),
    Scenario::new("Assemble the Players casts a creature with flash on the opponent's turn")
        .interaction(&[SAILOR])
        .at(2, P1, TurnStep::Upkeep)
        .battlefield(P0, &[PLAYERS, ISLAND])
        .library(P0, &[SAILOR, ISLAND])
        .actions(&[ME.casts(SAILOR), ME.controls(SAILOR, 1)]),
    Scenario::new("Assemble the Players casts another creature on the next turn")
        .interaction(&[SAILOR])
        .battlefield(P0, &[PLAYERS, ISLAND, ISLAND])
        .library(P0, &[SAILOR, SAILOR, ISLAND])
        .library(P1, &[PLAINS])
        .actions(&[
            ME.casts(SAILOR),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts(SAILOR),
            ME.controls(SAILOR, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CONUNDRUM, EMPTY_LIBRARY),
    (CONUNDRUM, SKIPPED_DRAWS),
    (NIV, FROM_MULTICOLORED),
    (NIV, COLOR_PAIRS),
    (GADABOUT, NAMELESS_BLOCKERS),
    (GADABOUT, HEXPROOF_ON_YOUR_TURN),
    (PLAYERS, ONCE_FROM_THE_TOP),
];
