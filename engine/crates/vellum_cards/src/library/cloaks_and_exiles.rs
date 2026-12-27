//! Face-down spells that cost less, cards cloaked from a look, and cards exiled face down: with
//! Goblin Maskmaker, Hide in Plain Sight, Connecting the Dots and Outrageous Robbery. Also mana
//! kept for face-down spells and for turning creatures face up, with Tin Street Gossip.

use vellum_card::{FaceIx, Zone};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const MASKMAKER: &str = names::GOBLIN_MASKMAKER;
const HIDE: &str = names::HIDE_IN_PLAIN_SIGHT;
const DOTS: &str = names::CONNECTING_THE_DOTS;
const ROBBERY: &str = names::OUTRAGEOUS_ROBBERY;
const GOSSIP: &str = names::TIN_STREET_GOSSIP;
/// An Aura that makes the permanent it enchants a land and nothing else.
const MOON: &str = names::IMPRISONED_IN_THE_MOON;
const DREAD: &str = names::MANIFEST_DREAD;
/// A creature with the mana cost {R}{G}, which one activation of Tin Street Gossip would pay.
const CRASHER: &str = names::RIP_CLAN_CRASHER;
/// A creature with morph, cast face down as a 2/2.
const MORPH: &str = names::ABZAN_GUIDE;
/// A creature with disguise, cast face down as a 2/2 with ward {2}.
const DISGUISE: &str = names::UNYIELDING_GATEKEEPER;
/// A creature with morph {1}{G}{G} and nothing that happens as it turns face up.
const HYSTRODON: &str = names::HYSTRODON;
const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const INSTANT: &str = props::INSTANT.card;

/// "Face-down spells you cast this turn cost {1} less to cast.": the {3} of a spell cast face
/// down, not the mana cost of a creature spell cast face up ([CR 708.4]): "effects that care about
/// the characteristics of a spell will see only the face-down spell’s characteristics". Each time
/// the ability resolves counts, and the effect ends with the turn.
///
/// [CR 708.4]: https://yawgatog.com/resources/magic-rules/#R7084
pub const SPELL_COSTS: &[Scenario] = &[
    Scenario::new("A spell cast face down costs {2} after Goblin Maskmaker attacked")
        .interaction(&[MORPH])
        .battlefield(
            P0,
            &[MASKMAKER, names::FOREST, names::FOREST, names::FOREST],
        )
        .hand(P0, &[MORPH])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MASKMAKER),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts_face(MORPH, FaceIx::DOWN),
            ME.tapped(names::FOREST, 2),
            Resolve,
            ME.face_down(MORPH, 1),
        ]),
    Scenario::new("Two Goblin Maskmakers take {2} off a spell cast face down for disguise")
        .interaction(&[DISGUISE])
        .battlefield(P0, &[MASKMAKER, MASKMAKER, names::PLAINS])
        .hand(P0, &[DISGUISE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MASKMAKER),
            ME.attacks_with(MASKMAKER),
            stack(2),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts_face(DISGUISE, FaceIx::DOWN_WARD),
            ME.tapped(names::PLAINS, 1),
            Resolve,
            ME.face_down(DISGUISE, 1),
        ]),
    Scenario::new("Goblin Maskmaker takes nothing off a creature spell cast face up")
        .interaction(&[DISGUISE])
        .battlefield(
            P0,
            &[MASKMAKER, names::PLAINS, names::PLAINS, names::PLAINS],
        )
        .hand(P0, &[DISGUISE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MASKMAKER),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(DISGUISE),
            ME.tapped(names::PLAINS, 2),
            Resolve,
            ME.pt(DISGUISE, 3, 2),
        ]),
    Scenario::new("A spell cast face down costs {3} again on the turn after the attack")
        .interaction(&[MORPH])
        .battlefield(
            P0,
            &[MASKMAKER, names::FOREST, names::FOREST, names::FOREST],
        )
        .hand(P0, &[MORPH])
        .library(P0, &[names::ISLAND; 3])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MASKMAKER),
            stack(1),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts_face(MORPH, FaceIx::DOWN),
            ME.tapped(names::FOREST, 3),
        ]),
];

const FORESTS: Scenario = Scenario::new("forests")
    .battlefield(P0, &[names::FOREST; 4])
    .hand(P0, &[HIDE]);

/// "Look at the top five cards of your library, cloak two of them, and put the rest on the bottom
/// of your library in a random order." Any card may be cloaked, each a 2/2 with ward {2}. With two
/// cards or fewer in the library, all of them are ([CR 609.3]): "If an effect attempts to do
/// something impossible, it does only as much as possible." A creature card that a rule keeps off
/// the battlefield stays in the library ([CR 701.58f]) and goes to its bottom with the rest.
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
/// [CR 701.58f]: https://yawgatog.com/resources/magic-rules/#R70158f
pub const CLOAKED_FROM_A_LOOK: &[Scenario] = &[
    FORESTS
        .titled("Hide in Plain Sight cloaks two of the five cards looked at")
        .library(
            P0,
            &[
                BEARS,
                INSTANT,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(HIDE),
            Resolve,
            ME.picks(BEARS),
            ME.picks(INSTANT),
            ME.face_down(BEARS, 1),
            ME.face_down(INSTANT, 1),
            ME.pt(INSTANT, 2, 2),
            ME.has_cards(Zone::Library, 4),
            ME.library_top(&[names::PLAINS]),
        ]),
    FORESTS
        .titled("Hide in Plain Sight cloaks the only two cards of a library")
        .library(P0, &[BEARS, names::ISLAND])
        .actions(&[
            ME.casts(HIDE),
            Resolve,
            ME.face_down(BEARS, 1),
            ME.face_down(names::ISLAND, 1),
            ME.has_cards(Zone::Library, 0),
        ]),
    FORESTS
        .titled("A card cloaked from a look has ward {2}, which counters an unpaid bolt")
        .interaction(&[names::LIGHTNING_BOLT])
        .library(P0, &[BEARS, names::ISLAND])
        .hand(P1, &[names::LIGHTNING_BOLT])
        .battlefield(P1, &[names::MOUNTAIN])
        .actions(&[
            ME.casts(HIDE),
            Resolve,
            ME.passes(),
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets(BEARS),
            THEM.has(Zone::Graveyard, names::LIGHTNING_BOLT, 1),
            ME.face_down(BEARS, 1),
        ]),
    Scenario::new("A creature card cloaked from a look turns face up for its mana cost")
        .battlefield(P0, &[names::FOREST; 6])
        .hand(P0, &[HIDE])
        .library(P0, &[BEARS, names::ISLAND])
        .actions(&[
            ME.casts(HIDE),
            Resolve,
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            ME.tapped(names::FOREST, 6),
            ME.face_down(BEARS, 0),
            ME.face_down(names::ISLAND, 1),
        ]),
    FORESTS
        .titled("Grafdigger's Cage leaves the cards chosen to be cloaked in the library")
        .battlefield(P1, &[names::GRAFDIGGERS_CAGE])
        .interaction(&[names::GRAFDIGGERS_CAGE])
        .library(P0, &[BEARS, ELK, names::PLAINS])
        .actions(&[
            ME.casts(HIDE),
            Resolve,
            ME.picks(BEARS),
            ME.picks(ELK),
            ME.face_down(BEARS, 0),
            ME.face_down(ELK, 0),
            ME.has_cards(Zone::Library, 3),
            ME.has(Zone::Graveyard, HIDE, 1),
        ]),
];

/// "Exile the top card of your library face down.", found again by the other ability of the same
/// enchantment alone ([CR 607.2a]): "The second ability refers only to cards in the exile zone that
/// were put there as a result of an instruction to exile them in the first ability." Each creature
/// that attacks exiles a card, and the pile goes to its owner's hand after the hand is discarded,
/// even an empty one.
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
pub const EXILED_FACE_DOWN: &[Scenario] = &[
    Scenario::new("Connecting the Dots exiles a card for each attacker and gives them back")
        .battlefield(P0, &[DOTS, BEARS, BEARS, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::SWAMP])
        .library(P0, &[INSTANT, names::ISLAND, names::PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            stack(2),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Exile, 2),
            ME.library_top(&[names::PLAINS]),
            ME.activates(DOTS, 1),
            ME.has(Zone::Graveyard, names::SWAMP, 1),
            ME.has(Zone::Graveyard, DOTS, 1),
            Resolve,
            ME.has_cards(Zone::Exile, 0),
            ME.has(Zone::Hand, INSTANT, 1),
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("Connecting the Dots pays with an empty hand and leaves another's pile alone")
        .battlefield(P0, &[DOTS, DOTS, BEARS, names::MOUNTAIN, names::MOUNTAIN])
        .library(P0, &[INSTANT, names::ISLAND, names::PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            stack(2),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Exile, 2),
            ME.activates(DOTS, 1),
            Resolve,
            ME.has_cards(Zone::Exile, 1),
            ME.has_cards(Zone::Hand, 1),
            ME.controls(DOTS, 1),
        ]),
    Scenario::new("A card exiled after Connecting the Dots left is never given back")
        .battlefield(P0, &[DOTS, BEARS, names::MOUNTAIN, names::MOUNTAIN])
        .library(P0, &[INSTANT, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            stack(1),
            ME.activates(DOTS, 1),
            Resolve,
            Resolve,
            stack(0),
            ME.has_cards(Zone::Exile, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

const SWAMPS: Scenario = Scenario::new("swamps")
    .battlefield(P0, &[names::SWAMP; 6])
    .hand(P0, &[ROBBERY]);

/// "Target opponent exiles the top X cards of their library face down. You may look at and play
/// those cards for as long as they remain exiled." The caster's mana is spent as though it were
/// mana of any type ([CR 609.4b]), and the lands of the pile use the normal land play.
///
/// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
pub const EXILED_AND_SEEN: &[Scenario] = &[
    SWAMPS
        .titled("Outrageous Robbery's caster plays an opponent's land and creature with black mana")
        .library(P1, &[BEARS, names::ISLAND, names::PLAINS])
        .actions(&[
            ME.casts(ROBBERY),
            ME.x(2),
            Resolve,
            THEM.has_cards(Zone::Exile, 2),
            THEM.library_top(&[names::PLAINS]),
            ME.casts(BEARS),
            ME.tapped(names::SWAMP, 6),
            Resolve,
            ME.controls(BEARS, 1),
            ME.plays(names::ISLAND),
            ME.controls(names::ISLAND, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
    SWAMPS
        .titled("Outrageous Robbery's exiled card is still playable two turns later")
        .library(P0, &[names::SWAMP; 3])
        .library(P1, &[ELK, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(ROBBERY),
            ME.x(1),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(ELK),
            Resolve,
            ME.controls(ELK, 1),
        ]),
    SWAMPS
        .titled("Outrageous Robbery for no cards exiles none")
        .library(P1, &[BEARS, names::ISLAND])
        .actions(&[
            ME.casts(ROBBERY),
            ME.x(0),
            Resolve,
            THEM.has_cards(Zone::Exile, 0),
            THEM.has_cards(Zone::Library, 2),
        ]),
    SWAMPS
        .titled("Outrageous Robbery exiles all of a library with fewer cards than X")
        .library(P1, &[BEARS, names::ISLAND])
        .actions(&[
            ME.casts(ROBBERY),
            ME.x(4),
            Resolve,
            THEM.has_cards(Zone::Exile, 2),
            THEM.has_cards(Zone::Library, 0),
        ]),
];

/// "Spend this mana only to cast face-down spells or to turn creatures face up." ([CR 106.6]):
/// "Some spells or abilities that produce mana restrict how that mana can be spent". A spell cast
/// face up is no face-down spell, whatever it could have been ([CR 708.4]), and a face-down
/// permanent that is no creature takes other mana to turn face up.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
/// [CR 708.4]: https://yawgatog.com/resources/magic-rules/#R7084
pub const FACE_DOWN_MANA: &[Scenario] = &[
    Scenario::new("Tin Street Gossip's mana casts a spell face down for morph")
        .interaction(&[MORPH])
        .battlefield(P0, &[GOSSIP, names::FOREST])
        .hand(P0, &[MORPH])
        .actions(&[
            ME.casts_face(MORPH, FaceIx::DOWN),
            ME.tapped(GOSSIP, 1),
            ME.tapped(names::FOREST, 1),
            Resolve,
            ME.face_down(MORPH, 1),
        ]),
    Scenario::new("Tin Street Gossip's mana casts a spell face down for disguise")
        .interaction(&[DISGUISE])
        .battlefield(P0, &[GOSSIP, names::PLAINS])
        .hand(P0, &[DISGUISE])
        .actions(&[
            ME.casts_face(DISGUISE, FaceIx::DOWN_WARD),
            ME.tapped(GOSSIP, 1),
            ME.tapped(names::PLAINS, 1),
            Resolve,
            ME.face_down(DISGUISE, 1),
        ]),
    Scenario::new("Tin Street Gossip's mana casts no creature spell face up")
        .permanents(P0, &[Permanent::new(GOSSIP)])
        .hand(P0, &[BEARS, names::FOREST])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: BEARS,
            available: false,
        })]),
    Scenario::new("Tin Street Gossip's mana turns a manifested creature face up")
        .interaction(&[DREAD])
        .battlefield(P0, &[GOSSIP, names::FOREST, names::FOREST])
        .hand(P0, &[DREAD])
        .library(P0, &[BEARS, INSTANT, names::ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(BEARS),
            ME.tapped(GOSSIP, 0),
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            ME.face_down(BEARS, 0),
            ME.tapped(GOSSIP, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
        ]),
    // Its {R} pays the generic mana of the morph cost {1}{G}{G}.
    Scenario::new("Tin Street Gossip's mana pays a morph cost")
        .interaction(&[HYSTRODON])
        .permanents(P0, &[Permanent::new(HYSTRODON).face_down()])
        .battlefield(P0, &[GOSSIP, names::FOREST])
        .actions(&[
            Action::TurnFaceUp {
                player: P0,
                card: HYSTRODON,
            },
            ME.face_down(HYSTRODON, 0),
            ME.tapped(GOSSIP, 1),
            ME.tapped(names::FOREST, 1),
        ]),
    // The land makes {C} itself, which pays none of {R}{G}.
    Scenario::new("Tin Street Gossip's mana turns no face-down land face up")
        .interaction(&[DREAD, MOON, CRASHER])
        .battlefield(P0, &[GOSSIP, names::FOREST, names::FOREST, names::FOREST])
        .hand(P0, &[DREAD, names::MOUNTAIN])
        .library(P0, &[CRASHER, INSTANT, names::ISLAND])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P1, &[MOON])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(CRASHER),
            ME.plays(names::MOUNTAIN),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(MOON),
            THEM.targets(CRASHER),
            Resolve,
            THEM.passes(),
            ME.creature(CRASHER, false),
            Action::TurnFaceUp {
                player: P0,
                card: CRASHER,
            },
            ME.face_down(CRASHER, 0),
            ME.tapped(names::FOREST, 3),
            ME.tapped(names::MOUNTAIN, 1),
            ME.tapped(GOSSIP, 0),
            advance_to(2, TurnStep::BeginningOfCombat),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MASKMAKER, SPELL_COSTS),
    (HIDE, CLOAKED_FROM_A_LOOK),
    (DOTS, EXILED_FACE_DOWN),
    (ROBBERY, EXILED_AND_SEEN),
    (GOSSIP, FACE_DOWN_MANA),
];
