//! Instant and sorcery cards put onto the battlefield face down as 3/3 creatures that remember the
//! card's name and cast copies of it. The two abilities are copiable, and the noted name is not (see
//! [CR 707.2]).
//!
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072

use vellum_card::{Colors, DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to, stack};

use crate::names;

const MAGAR: &str = names::MAGAR_OF_THE_MAGIC_STRINGS;
/// "Creatures you control have haste."
const FERVOR: &str = names::FERVOR;
const BOLT: &str = names::LIGHTNING_BOLT;
/// "Draw two cards."
const DIVINATION: &str = names::DIVINATION;
/// A split card, "Fire" and "Ice".
const FIRE_ICE: &str = names::FIRE_ICE;
/// "You may have this creature enter as a copy of any creature on the battlefield."
const CLONE: &str = names::CLONE;
const UNSUMMON: &str = names::UNSUMMON;
const TREASON: &str = names::ACT_OF_TREASON;
/// "Create a token that's a copy of target creature you control."
const COUNTERPART: &str = names::CACKLING_COUNTERPART;
/// "Exile target creature you control, then return that card to the battlefield under your control."
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
/// "Turn target face-down creature an opponent controls face up."
const BREAK_OPEN: &str = names::BREAK_OPEN;
/// "Until end of turn, target creature loses all abilities and becomes a blue Frog with base power
/// and toughness 1/1."
const FROG: &str = names::TURN_TO_FROG;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
/// What a face-up copy of the face-down creature is called: nothing.
const NAMELESS: &str = "";

/// Magar of the Magic Strings, one activation on each of its cards.
pub const NOTED: &[Scenario] = &[
    Scenario::new("a face-down Lightning Bolt is a colorless 3/3 that casts a copy of itself")
        .interaction(&[FERVOR, BOLT])
        .battlefield(P0, &[MAGAR, FERVOR, SWAMP, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[BOLT])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            ME.face_down(BOLT, 1),
            ME.pt(BOLT, 3, 3),
            ME.colored(Zone::Battlefield, BOLT, Colors::NONE),
            ME.passes(),
            ME.attacks_with(BOLT),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(17),
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(14),
            // The copy is gone and the card is still the creature.
            ME.face_down(BOLT, 1),
            ME.has(Zone::Graveyard, BOLT, 0),
        ]),
    Scenario::new("a copy of the card with the noted name need not be cast")
        .interaction(&[FERVOR, BOLT])
        .battlefield(P0, &[MAGAR, FERVOR, SWAMP, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[BOLT])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            ME.passes(),
            ME.attacks_with(BOLT),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            stack(0),
            THEM.life(17),
            ME.has(Zone::Graveyard, BOLT, 0),
        ]),
    Scenario::new("two face-down cards each cast a copy of the card noted for them")
        .interaction(&[FERVOR, BOLT, DIVINATION])
        .battlefield(
            P0,
            &[
                MAGAR, FERVOR, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .graveyard(P0, &[BOLT, DIVINATION])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(MAGAR, 0),
            ME.targets(BOLT),
            Resolve,
            ME.activates(MAGAR, 0),
            Resolve,
            ME.passes(),
            ME.attacks_with(DIVINATION),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(17),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.face_down(BOLT, 1),
        ]),
    // The split card has both names, and either half of the copy may be cast (see CR 709.3).
    Scenario::new("a half of a noted split card is cast from the copy")
        .interaction(&[FERVOR, FIRE_ICE])
        .battlefield(P0, &[MAGAR, FERVOR, SWAMP, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[FIRE_ICE])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            ME.passes(),
            ME.attacks_with(FIRE_ICE),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.deciding(DecisionKind::CastOffer, 3),
            ME.chooses(DecisionKind::CastOffer, FIRE_ICE),
            ME.target_count(1),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
            ME.face_down(FIRE_ICE, 1),
        ]),
    Scenario::new("a face-up token copy has no noted name to cast a copy with")
        .interaction(&[FERVOR, BOLT, COUNTERPART])
        .battlefield(
            P0,
            &[
                MAGAR, FERVOR, SWAMP, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND,
            ],
        )
        .graveyard(P0, &[BOLT])
        .hand(P0, &[COUNTERPART])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            ME.casts(COUNTERPART),
            ME.targets(BOLT),
            Resolve,
            ME.token_pt(NAMELESS, 3, 3),
            ME.passes(),
            ME.attacks_with(NAMELESS),
            ME.done_attacking(),
            // Its ability finds no name, so there is no card to copy and nothing to cast.
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    Scenario::new("a Clone that copied the face-down creature is exiled as it leaves")
        .interaction(&[BOLT, CLONE, UNSUMMON])
        .battlefield(
            P0,
            &[
                MAGAR, SWAMP, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .graveyard(P0, &[BOLT])
        .hand(P0, &[CLONE, UNSUMMON])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(BOLT),
            ME.pt(NAMELESS, 3, 3),
            ME.casts(UNSUMMON),
            ME.targets(NAMELESS),
            Resolve,
            ME.has(Zone::Exile, CLONE, 1),
            ME.has(Zone::Hand, CLONE, 0),
        ]),
    Scenario::new("whoever controls the creature as it deals the damage casts the copy")
        .interaction(&[BOLT, TREASON])
        .battlefield(P0, &[MAGAR, SWAMP, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[BOLT])
        .library(P1, &[ISLAND, ISLAND])
        .hand(P1, &[TREASON])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(TREASON),
            THEM.targets(BOLT),
            Resolve,
            THEM.passes(),
            THEM.attacks_with(BOLT),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::CombatDamage),
            ME.life(17),
            Resolve,
            THEM.chooses(DecisionKind::CastOffer, BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(14),
        ]),
    // See CR 608.2h: the ability uses what the creature last knew.
    Scenario::new("a creature returned to a hand is exiled, and its trigger still casts the copy")
        .interaction(&[FERVOR, BOLT, UNSUMMON])
        .battlefield(P0, &[MAGAR, FERVOR, SWAMP, MOUNTAIN, MOUNTAIN, ISLAND])
        .graveyard(P0, &[BOLT])
        .hand(P0, &[UNSUMMON])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BOLT),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            ME.casts(UNSUMMON),
            ME.targets(BOLT),
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Hand, BOLT, 0),
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            ME.has(Zone::Exile, BOLT, 1),
        ]),
    Scenario::new("the trigger of a creature whose Magar has left still casts the copy")
        .interaction(&[FERVOR, BOLT, UNSUMMON])
        .battlefield(P0, &[MAGAR, FERVOR, SWAMP, MOUNTAIN, MOUNTAIN, ISLAND])
        .graveyard(P0, &[BOLT])
        .hand(P0, &[UNSUMMON])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            ME.casts(UNSUMMON),
            ME.targets(MAGAR),
            Resolve,
            ME.passes(),
            ME.attacks_with(BOLT),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
        ]),
    // See CR 304.4: "Instants can't enter the battlefield."
    Scenario::new("an instant that Cloudshift exiles stays in exile")
        .interaction(&[BOLT, CLOUDSHIFT])
        .battlefield(P0, &[MAGAR, SWAMP, MOUNTAIN, MOUNTAIN, PLAINS])
        .graveyard(P0, &[BOLT])
        .hand(P0, &[CLOUDSHIFT])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            ME.casts(CLOUDSHIFT),
            ME.targets(BOLT),
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            ME.controls(BOLT, 0),
        ]),
    // See CR 708.10: it is revealed and stays face down.
    Scenario::new("a face-down instant can't be turned face up")
        .interaction(&[BOLT, BREAK_OPEN])
        .battlefield(P0, &[MAGAR, SWAMP, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[BOLT])
        .hand(P1, &[BREAK_OPEN])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            ME.passes(),
            // Nobody can respond, so it resolves at once.
            THEM.casts(BREAK_OPEN),
            THEM.has(Zone::Graveyard, BREAK_OPEN, 1),
            ME.face_down(BOLT, 1),
            ME.pt(BOLT, 3, 3),
        ]),
    Scenario::new("a creature with no abilities left goes to its owner's hand")
        .interaction(&[BOLT, FROG, UNSUMMON])
        .battlefield(
            P0,
            &[MAGAR, SWAMP, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND],
        )
        .graveyard(P0, &[BOLT])
        .hand(P0, &[FROG, UNSUMMON])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            ME.casts(FROG),
            ME.targets(BOLT),
            Resolve,
            ME.casts(UNSUMMON),
            ME.targets(BOLT),
            Resolve,
            ME.has(Zone::Hand, BOLT, 1),
            ME.has(Zone::Exile, BOLT, 0),
        ]),
    Scenario::new("a countered copy ceases to exist and its creature stays")
        .interaction(&[FERVOR, BOLT])
        .battlefield(P0, &[MAGAR, FERVOR, SWAMP, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ISLAND, ISLAND])
        .graveyard(P0, &[BOLT])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.activates(MAGAR, 0),
            Resolve,
            ME.passes(),
            ME.attacks_with(BOLT),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            THEM.casts(COUNTERSPELL),
            THEM.has(Zone::Graveyard, COUNTERSPELL, 1),
            stack(0),
            THEM.life(17),
            ME.face_down(BOLT, 1),
            ME.has(Zone::Graveyard, BOLT, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(MAGAR, NOTED)];
