//! Spells cast for a cost of mana that a rule change lets their caster pay rather than their mana
//! cost ([`vellum_card::Governed::AlternativeCost`]): for any spell (Leyline of Mutation), and
//! once each turn for one cast from exile (Warped Space). And spells cast for nothing, once on each
//! of a player's turns ([`vellum_card::Governed::CastFreeOnceEachTurn`]).
//!
//! [CR 118.9a](https://yawgatog.com/resources/magic-rules/#R1189a): "Only one alternative cost can
//! be applied to any one spell as it's being cast."

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const LEYLINE: &str = names::LEYLINE_OF_MUTATION;
const ROOM: &str = names::CHARRED_FOYER_WARPED_SPACE;
const DRAGON: &str = names::SHIVAN_DRAGON;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const BURST: &str = names::BURST_LIGHTNING;
const BALLISTA: &str = names::WALKING_BALLISTA;
const THALIA: &str = names::THALIA_GUARDIAN_OF_THRABEN;
const MOUNTAIN: &str = names::MOUNTAIN;
const ONE: &str = names::ONE_WITH_THE_MULTIVERSE;
const MAGE: &str = names::TRINKET_MAGE;
const WURM: &str = names::PANGLACIAL_WURM;
const THOPTER: &str = crate::props::COLORLESS_CREATURE.card;
const OMNISCIENCE: &str = names::OMNISCIENCE;
const VENGEANCE: &str = names::FINAL_VENGEANCE;
const AMBUSH: &str = crate::props::FLASH_CREATURE.card;

/// Paying {W}{U}{B}{R}{G}, and paying {0} for a spell cast from exile or nothing for one cast from a
/// hand or a library.
const FIVE_COLORS: Castings = Castings::NONE.with_keyed(2);
const NOTHING: Castings = Castings::NONE.with_keyed(3);

const fn casts(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// "You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast."
pub const FOR_ANY_SPELL: &[Scenario] = &[
    // Shivan Dragon costs {4}{R}{R}, and one Mountain makes red mana.
    Scenario::new("a spell is cast for one mana of each color rather than its mana cost")
        .interaction(&[DRAGON])
        .battlefield(
            P0,
            &[
                LEYLINE,
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                MOUNTAIN,
                names::FOREST,
            ],
        )
        .hand(P0, &[DRAGON])
        .actions(&[
            casts(DRAGON, FIVE_COLORS),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(names::ISLAND, 1),
            ME.tapped(names::SWAMP, 1),
            ME.tapped(MOUNTAIN, 1),
            ME.tapped(names::FOREST, 1),
        ]),
    Scenario::new("a spell may still be cast for its mana cost beside one mana of each color")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                LEYLINE,
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                MOUNTAIN,
                names::FOREST,
            ],
        )
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.tapped(MOUNTAIN, 1),
            ME.tapped(names::PLAINS, 0),
        ]),
    // "If a spell has {X} in its mana cost, you must choose 0 as the value of X": Walking Ballista
    // enters with no counters, a 0/0.
    Scenario::new("X is 0 in a spell cast for one mana of each color")
        .interaction(&[BALLISTA])
        .battlefield(
            P0,
            &[
                LEYLINE,
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                MOUNTAIN,
                names::FOREST,
            ],
        )
        .hand(P0, &[BALLISTA])
        .actions(&[
            casts(BALLISTA, FIVE_COLORS),
            Resolve,
            ME.controls(BALLISTA, 0),
            ME.has(Zone::Graveyard, BALLISTA, 1),
        ]),
    // An additional cost and a cost increase are paid with it (see CR 601.2f): kicker {4}, and
    // Thalia's {1} for a noncreature spell.
    Scenario::new("a kicker and a cost increase are paid beside one mana of each color")
        .interaction(&[BURST, THALIA])
        .battlefield(
            P0,
            &[
                LEYLINE,
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[THALIA])
        .hand(P0, &[BURST])
        .actions(&[
            casts(BURST, Castings::only(0).with_keyed(2)),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            ME.tapped(MOUNTAIN, 6),
            ME.tapped(names::FOREST, 1),
        ]),
];

/// "Once each turn, you may pay {0} rather than pay the mana cost for a spell you cast from
/// exile." Charred Foyer, the Room's other half, exiles the cards and lets them be played.
pub const ONCE_FROM_EXILE: &[Scenario] = &[
    // Each Room exiles a card, and only one of them has Warped Space. With nothing to pay for
    // either card, P0 may pass, cast Lightning Bolt from hand or cast either card for {0}, and
    // once the Dragon is cast, pass, cast Lightning Bolt or activate the Dragon.
    Scenario::new("one spell each turn is cast from exile for {0}")
        .interaction(&[DRAGON, BOLT])
        .at(2, P1, TurnStep::End)
        .permanents(
            P0,
            &[
                Permanent::new(ROOM).doors(true, true),
                Permanent::new(ROOM).doors(true, false),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[BOLT])
        .library(P0, &[DRAGON, BEARS, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, ROOM),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Exile, 2),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(names::ISLAND),
            ME.deciding(DecisionKind::Priority, 4),
            casts(DRAGON, NOTHING),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.tapped(MOUNTAIN, 0),
            ME.has(Zone::Exile, BEARS, 1),
            ME.deciding(DecisionKind::Priority, 3),
        ]),
    Scenario::new("each of two Rooms lets one spell be cast from exile for {0}")
        .interaction(&[DRAGON])
        .at(2, P1, TurnStep::End)
        .permanents(
            P0,
            &[
                Permanent::new(ROOM).doors(true, true),
                Permanent::new(ROOM).doors(true, true),
            ],
        )
        .library(P0, &[DRAGON, BEARS, names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            casts(DRAGON, NOTHING),
            ME.chooses(DecisionKind::ChooseObject, ROOM),
            Resolve,
            casts(BEARS, NOTHING),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.controls(BEARS, 1),
        ]),
];

/// "Once during each of your turns, you may cast a spell from your hand or the top of your library
/// without paying its mana cost."
pub const FREE_ONCE_EACH_TURN: &[Scenario] = &[
    // P0 has no mana. Once the Dragon is cast, P0 may only pass or play the Island on top of the
    // library: the Bears in hand cost mana now.
    Scenario::new("one spell on your turn is cast from your hand without paying")
        .interaction(&[DRAGON])
        .battlefield(P0, &[ONE])
        .hand(P0, &[DRAGON, BEARS])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            casts(DRAGON, NOTHING),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    // The cast from the library uses the turn's offer, so the Bears in hand cost mana.
    Scenario::new("one spell on your turn is cast from your library without paying")
        .interaction(&[DRAGON])
        .battlefield(P0, &[ONE])
        .hand(P0, &[BEARS])
        .library(P0, &[DRAGON, names::ISLAND, names::ISLAND])
        .actions(&[
            casts(DRAGON, NOTHING),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.library_top(&[names::ISLAND, names::ISLAND]),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("each of two enchantments lets one spell be cast without paying")
        .interaction(&[DRAGON])
        .battlefield(P0, &[ONE, ONE])
        .hand(P0, &[DRAGON, BEARS, BEARS])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            casts(DRAGON, NOTHING),
            ME.chooses(DecisionKind::ChooseObject, ONE),
            Resolve,
            casts(BEARS, NOTHING),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.controls(BEARS, 1),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    // Ruling of 2022-10-14: "you will need to track which enchantment's permission you are using to
    // cast a spell this way". The enchantment used is sacrificed, and the other still offers a cast.
    // The only creature is targeted without a question.
    Scenario::new("an enchantment used for a cast is sacrificed to pay for it")
        .interaction(&[VENGEANCE, DRAGON])
        .battlefield(P0, &[ONE, ONE])
        .hand(P0, &[VENGEANCE, DRAGON])
        .library(P0, &[names::ISLAND; 3])
        .battlefield(P1, &[BEARS])
        .actions(&[
            casts(VENGEANCE, NOTHING),
            ME.chooses(DecisionKind::ChooseObject, ONE),
            ME.chooses(DecisionKind::ChooseObject, ONE),
            Resolve,
            ME.controls(ONE, 1),
            THEM.controls(BEARS, 0),
            casts(DRAGON, NOTHING),
            Resolve,
            ME.controls(DRAGON, 1),
        ]),
    // Another free cast leaves the offer for a spell the other effect does not reach.
    Scenario::new("a spell cast free for another reason does not use the turn's offer")
        .interaction(&[DRAGON, OMNISCIENCE])
        .battlefield(P0, &[ONE, OMNISCIENCE])
        .hand(P0, &[DRAGON])
        .library(P0, &[BEARS, names::ISLAND, names::ISLAND])
        .actions(&[
            casts(DRAGON, Castings::FREE),
            Resolve,
            casts(BEARS, NOTHING),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("a spell cast without paying is offered again on your next turn")
        .interaction(&[DRAGON])
        .battlefield(P0, &[ONE])
        .hand(P0, &[DRAGON, BEARS])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            casts(DRAGON, NOTHING),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            casts(BEARS, NOTHING),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    // "During each of your turns": with no mana P0 could cast the creature with flash only for
    // nothing, so P0 is not asked, and the Bolt resolves as P1 passes.
    Scenario::new("no spell is cast without paying on an opponent's turn")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ONE])
        .hand(P0, &[AMBUSH])
        .library(P0, &[names::ISLAND; 3])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT, names::ISLAND])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            THEM.passes(),
            ME.life(17),
            THEM.deciding(DecisionKind::Priority, 2),
        ]),
    // "The top of your library": P0 searches with Trinket Mage's ability and sees Panglacial Wurm
    // under the artifact card. With no mana left, P0 may only find the artifact or nothing.
    Scenario::new("a card below the top of a searched library isn't cast without paying")
        .interaction(&[MAGE, WURM])
        .battlefield(P0, &[ONE, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[MAGE])
        .library(P0, &[THOPTER, WURM, names::PLAINS, names::FOREST])
        .actions(&[
            ME.casts(MAGE),
            Resolve,
            Resolve,
            ME.yes(),
            ME.deciding(DecisionKind::ChooseUpTo, 2),
        ]),
    // "If a spell has {X} in its mana cost, you must choose 0 as the value of X" (see CR 107.3b):
    // Walking Ballista enters with no counters, a 0/0.
    Scenario::new("X is 0 in a spell cast without paying once each turn")
        .interaction(&[BALLISTA])
        .battlefield(P0, &[ONE])
        .hand(P0, &[BALLISTA])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            casts(BALLISTA, NOTHING),
            Resolve,
            ME.controls(BALLISTA, 0),
            ME.has(Zone::Graveyard, BALLISTA, 1),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LEYLINE, FOR_ANY_SPELL),
    (ROOM, ONCE_FROM_EXILE),
    (ONE, FREE_ONCE_EACH_TURN),
];
