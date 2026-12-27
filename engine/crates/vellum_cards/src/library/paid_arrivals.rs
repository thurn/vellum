//! Creatures that arrive attacking or from exile, and triggers about damaged blockers and
//! creatures turned face up: with Alesha, Who Smiles at Death, Temur War Shaman, Torrent Elemental
//! and Arashin War Beast.

use vellum_card::FaceIx;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ALESHA: &str = names::ALESHA_WHO_SMILES_AT_DEATH;
const SHAMAN: &str = names::TEMUR_WAR_SHAMAN;
const ELEMENTAL: &str = names::TORRENT_ELEMENTAL;
const BEAST: &str = names::ARASHIN_WAR_BEAST;
/// A 1/2 that gets +2/+0 whenever it attacks.
const MARAUDER: &str = names::BORDERLAND_MARAUDER;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const CREMATE: &str = names::CREMATE;
const RAGE: &str = names::TEMUR_BATTLE_RAGE;
/// A 0/8 Wall, which survives one damage step of a 6/6 and not two.
const WALL: &str = names::WALL_OF_STONE;
/// A land with morph.
const CAVERN: &str = names::ZOETIC_CAVERN;
const MURDER: &str = names::MURDER;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const INSTANT: &str = props::INSTANT.card;

/// Alesha attacks with a creature card to return and the mana to pay for it.
const ALESHA_ATTACKS: Scenario = Scenario::new("")
    .battlefield(P0, &[ALESHA, names::PLAINS, names::SWAMP])
    .graveyard(P0, &[BEARS]);

/// "If you do, return target creature card with power 2 or less from your graveyard to the
/// battlefield tapped and attacking." The power is read in the graveyard only, and the creature
/// is never declared as an attacker ([CR 508.4]).
///
/// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
pub const PAID_ARRIVAL: &[Scenario] = &[
    ALESHA_ATTACKS
        .titled("the returned creature attacks even when an anthem makes it larger than two")
        .interaction(&[ANTHEM])
        .battlefield(P0, &[ALESHA, ANTHEM, names::PLAINS, names::SWAMP])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ALESHA),
            Resolve,
            ME.yes(),
            ME.controls(BEARS, 1),
            ME.tapped(BEARS, 1),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(names::SWAMP, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(13),
        ]),
    ALESHA_ATTACKS
        .titled("the returned creature was never declared, so its attack ability stays quiet")
        .interaction(&[MARAUDER])
        .graveyard(P0, &[MARAUDER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ALESHA),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
        ]),
    ALESHA_ATTACKS
        .titled("declining the payment leaves the creature card in the graveyard")
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ALESHA),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.tapped(names::PLAINS, 0),
        ]),
    ALESHA_ATTACKS
        .titled("a creature card with power three is no target")
        .graveyard(P0, &[WOLF])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ALESHA),
            stack(0),
            ME.has(Zone::Graveyard, WOLF, 1),
        ]),
    ALESHA_ATTACKS
        .titled("a target that left the graveyard is found before anything is paid")
        .interaction(&[CREMATE])
        .battlefield(P1, &[names::SWAMP])
        .hand(P1, &[CREMATE])
        .library(P1, &[names::ISLAND])
        .hand(P0, &[names::FOREST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(ALESHA),
            THEM.casts(CREMATE),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(BEARS, 0),
            ME.tapped(names::PLAINS, 0),
            ME.tapped(names::SWAMP, 0),
        ]),
    ALESHA_ATTACKS
        .titled("the returned creature may attack another opponent than Alesha does")
        .seats(3)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ALESHA),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            Resolve,
            ME.yes(),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            Player(P2).life(18),
        ]),
];

/// The Beast attacks and two creatures block it.
const BEAST_BLOCKED: Scenario = Scenario::new("")
    .battlefield(P0, &[BEAST])
    .battlefield(P1, &[BEARS, ELK])
    .library(P0, &[BEARS, INSTANT, names::ISLAND]);

/// "Whenever this creature deals combat damage to one or more blocking creatures": once for each
/// combat damage step that damages a blocker ([CR 510.2]).
///
/// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
pub const DAMAGED_BLOCKERS: &[Scenario] = &[
    BEAST_BLOCKED
        .titled("two blockers damaged in one step give one manifest")
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEAST),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::Blocker, ELK),
            ME.chooses(DecisionKind::DamageDivision, BEARS),
            ME.chooses(DecisionKind::DamageDivision, ELK),
            stack(1),
            Resolve,
            ME.face_down(BEARS, 1),
            ME.face_down(INSTANT, 0),
        ]),
    Scenario::new("an unblocked attack damages no blocker")
        .battlefield(P0, &[BEAST])
        .library(P0, &[BEARS, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEAST),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
            ME.face_down(BEARS, 0),
        ]),
    Scenario::new("first strike damage and normal damage each give a manifest")
        .interaction(&[RAGE, WALL])
        .battlefield(P0, &[BEAST, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[RAGE])
        .battlefield(P1, &[WALL])
        .library(P0, &[BEARS, INSTANT, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.casts(RAGE),
            ME.targets(BEAST),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEAST),
            THEM.chooses(DecisionKind::Blocker, WALL),
            advance_to(1, TurnStep::PostcombatMain),
            ME.face_down(BEARS, 1),
            ME.face_down(INSTANT, 1),
        ]),
];

/// The Shaman is cast with mana to spare and manifests a 2/2 creature card, facing another 2/2.
/// Casting it lets every engine play the position, rather than setting a face-down card up.
const SHAMAN_CAST: Scenario = Scenario::new("")
    .battlefield(P0, &[names::FOREST; 8])
    .hand(P0, &[SHAMAN])
    .library(P0, &[BEARS, names::ISLAND])
    .battlefield(P1, &[ELK]);

/// "Whenever a permanent you control is turned face up, if it's a creature, you may have it fight
/// target creature you don't control." The creature that was turned up fights, and nothing fights
/// in its place once it has left ([CR 701.14b]).
///
/// [CR 701.14b]: https://yawgatog.com/resources/magic-rules/#R70114b
pub const TURNED_UP_FIGHTS: &[Scenario] = &[
    SHAMAN_CAST
        .titled("the creature turned face up fights")
        .actions(&[
            ME.casts(SHAMAN),
            Resolve,
            Resolve,
            ME.face_down(BEARS, 1),
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            stack(1),
            Resolve,
            ME.yes(),
            THEM.controls(ELK, 0),
        ]),
    SHAMAN_CAST
        .titled("a creature removed in response does not fight")
        .interaction(&[MURDER])
        .battlefield(P1, &[ELK, names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(SHAMAN),
            Resolve,
            Resolve,
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            THEM.casts(MURDER),
            THEM.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 0),
            THEM.controls(ELK, 1),
        ]),
    Scenario::new("a land turned face up is no creature and fights nothing")
        .interaction(&[CAVERN])
        .battlefield(P0, &[names::FOREST; 5])
        .permanents(P0, &[Permanent::new(SHAMAN)])
        .hand(P0, &[CAVERN])
        .battlefield(P1, &[ELK])
        .actions(&[
            ME.casts_face(CAVERN, FaceIx::DOWN),
            Resolve,
            Action::TurnFaceUp {
                player: P0,
                card: CAVERN,
            },
            stack(0),
            ME.face_down(CAVERN, 0),
            THEM.controls(ELK, 1),
        ]),
];

/// The Elemental in exile with the mana to return it, in blue and green. The Bolt gives its
/// owner something to do whenever they have priority.
const ELEMENTAL_IN_EXILE: Scenario = Scenario::new("")
    .battlefield(
        P0,
        &[
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::MOUNTAIN,
        ],
    )
    .hand(P0, &[BOLT])
    .exile(P0, &[ELEMENTAL]);

/// Whether priority offers the ability of the Elemental in exile.
const fn offered(player: vellum_engine::Seat, available: bool) -> Action {
    Action::assert(Assertion::ActivationAvailable {
        player,
        card: ELEMENTAL,
        available,
    })
}

/// "Put this card from exile onto the battlefield tapped. Activate only as a sorcery." and
/// "Whenever this creature attacks, tap all creatures defending player controls."
/// ([CR 113.6m], [CR 508.5]).
///
/// [CR 113.6m]: https://yawgatog.com/resources/magic-rules/#R1136m
/// [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
pub const FROM_EXILE: &[Scenario] = &[
    ELEMENTAL_IN_EXILE
        .titled("the Elemental returns tapped from exile")
        .interaction(&[BOLT])
        .actions(&[
            offered(P0, true),
            ME.activates(ELEMENTAL, 1),
            Resolve,
            ME.controls(ELEMENTAL, 1),
            ME.tapped(ELEMENTAL, 1),
        ]),
    ELEMENTAL_IN_EXILE
        .titled("the Elemental is not returned outside a main phase")
        .interaction(&[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            offered(P0, false),
        ]),
    ELEMENTAL_IN_EXILE
        .titled("only the owner returns the Elemental")
        .interaction(&[BOLT])
        .battlefield(
            P1,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
            ],
        )
        .hand(P1, &[BOLT])
        .at(1, P1, TurnStep::PrecombatMain)
        .actions(&[offered(P1, false), THEM.passes(), offered(P0, false)]),
    ELEMENTAL_IN_EXILE
        .titled("the Elemental is not returned from a graveyard")
        .interaction(&[BOLT])
        .exile(P0, &[])
        .graveyard(P0, &[ELEMENTAL])
        .actions(&[offered(P0, false)]),
    Scenario::new("its attack taps the creatures of the defending player alone")
        .seats(3)
        .battlefield(P0, &[ELEMENTAL])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[ELK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELEMENTAL),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            Resolve,
            THEM.tapped(BEARS, 1),
            Player(P2).tapped(ELK, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ALESHA, PAID_ARRIVAL),
    (BEAST, DAMAGED_BLOCKERS),
    (SHAMAN, TURNED_UP_FIGHTS),
    (ELEMENTAL, FROM_EXILE),
];
