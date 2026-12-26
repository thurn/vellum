//! "If a creature card with flying was exiled with this creature's delve ability, this creature has
//! flying": the keywords a permanent has from the cards its spell's delve exiled
//! ([`vellum_card::LentFrom::DelvePayment`]). They are read as the cost is paid, and belong to the
//! one object that the spell became ([CR 400.7d]): "An ability of a permanent can reference
//! information about the spell that became that permanent as it resolved, including what costs were
//! paid to cast that spell or what mana was spent to pay those costs."
//!
//! [CR 400.7d]: https://yawgatog.com/resources/magic-rules/#R4007d

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const FLAYER: &str = names::SOULFLAYER;
/// Flying, first strike, vigilance, trample and haste.
const AKROMA: &str = names::AKROMA_ANGEL_OF_WRATH;
/// Flying, deathtouch and lifelink.
const NIGHTHAWK: &str = names::VAMPIRE_NIGHTHAWK;
/// Hexproof.
const BOGLE: &str = names::SLIPPERY_BOGLE;
/// A Vehicle with flying, which is no creature card.
const COPTER: &str = names::SMUGGLERS_COPTER;
const COUNTER: &str = names::COUNTERSPELL;
const REANIMATE: &str = names::REANIMATE;
const FLICKER: &str = names::CLOUDSHIFT;
const CLONE: &str = names::CLONE;
const STEAL: &str = names::CONTROL_MAGIC;
const ASSAULT: &str = names::PROCESSOR_ASSAULT;
const MURDER: &str = names::MURDER;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
/// A 0/8 with defender and neither flying nor reach. It never attacks, and it survives a block.
const WALL: &str = names::WALL_OF_STONE;
/// A 0/7 of the same kind for the other side of the table.
const OTHER_WALL: &str = names::WALL_OF_ICE;
/// The third player.
const OTHER: Player = Player(P2);

/// Two Swamps for {B}{B}, and a Wall that could block a creature on the ground. Four cards in the
/// graveyard pay the {4}.
const READY: Scenario = Scenario::setup()
    .hand(P0, &[FLAYER])
    .battlefield(P0, &[SWAMP, SWAMP])
    .battlefield(P1, &[WALL])
    .library(P0, &[SWAMP; 3])
    .library(P1, &[SWAMP; 3]);

/// Three cards with no keywords, which pay the rest beside one that has some.
const WITH_NIGHTHAWK: &[&str] = &[NIGHTHAWK, SWAMP, SWAMP, SWAMP];

const DELVED: &[Scenario] = &[
    READY
        .titled("Soulflayer has every named keyword of two delved creature cards")
        .interaction(&[AKROMA])
        .graveyard(P0, &[AKROMA, NIGHTHAWK, SWAMP, SWAMP])
        .actions(&[
            ME.casts(FLAYER),
            ME.has_cards(Zone::Exile, 4),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            // Haste, and flying over the Wall. It stays untapped, and lifelink gains 4 life.
            ME.passes(),
            ME.attacks_with(FLAYER),
            ME.tapped(FLAYER, 0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.life(24),
        ]),
    READY
        .titled("a delved Vehicle card with flying gives Soulflayer nothing")
        .interaction(&[COPTER])
        .graveyard(P0, &[COPTER, SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(FLAYER),
            ME.has(Zone::Exile, COPTER, 1),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLAYER),
            THEM.chooses(DecisionKind::Blocker, WALL),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    // Only the cards exiled count, and mana pays the rest.
    READY
        .titled("a creature card left in the graveyard gives Soulflayer nothing")
        .interaction(&[AKROMA])
        .battlefield(P0, &[SWAMP; 5])
        .graveyard(P0, &[AKROMA, NIGHTHAWK])
        .actions(&[
            ME.casts(FLAYER),
            ME.picks_up_to(NIGHTHAWK),
            ME.done_picking(),
            ME.has(Zone::Exile, NIGHTHAWK, 1),
            ME.has(Zone::Graveyard, AKROMA, 1),
            ME.tapped(SWAMP, 5),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLAYER),
            // No vigilance.
            ME.tapped(FLAYER, 1),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.life(24),
        ]),
    READY
        .titled("Soulflayer keeps flying after the delved card leaves exile")
        .interaction(&[ASSAULT])
        .battlefield(P0, &[SWAMP, SWAMP, OTHER_WALL])
        .graveyard(P0, WITH_NIGHTHAWK)
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, WALL])
        .hand(P1, &[ASSAULT])
        .actions(&[
            ME.casts(FLAYER),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(ASSAULT),
            THEM.targets(OTHER_WALL),
            THEM.picks(NIGHTHAWK),
            ME.has(Zone::Graveyard, NIGHTHAWK, 1),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLAYER),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.life(24),
        ]),
    READY
        .titled("an opponent can't target a Soulflayer that delved a card with hexproof")
        .interaction(&[MURDER])
        .battlefield(P1, &[SWAMP; 3])
        .graveyard(P0, &[BOGLE, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(FLAYER),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            Action::assert(Assertion::CastAvailable {
                player: P1,
                zone: Zone::Hand,
                card: MURDER,
                available: false,
            }),
        ]),
    READY
        .titled("a flickered Soulflayer has nothing from what it delved")
        .interaction(&[FLICKER])
        .hand(P0, &[FLAYER, FLICKER, PLAINS])
        .graveyard(P0, WITH_NIGHTHAWK)
        .actions(&[
            ME.casts(FLAYER),
            Resolve,
            ME.plays(PLAINS),
            ME.casts(FLICKER),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLAYER),
            THEM.chooses(DecisionKind::Blocker, WALL),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(20),
            ME.life(20),
        ]),
    READY
        .titled("a countered Soulflayer comes back with nothing from its delve")
        .interaction(&[REANIMATE])
        .hand(P0, &[FLAYER, REANIMATE, SWAMP])
        .graveyard(P0, WITH_NIGHTHAWK)
        .battlefield(P1, &[ISLAND, ISLAND, WALL])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(FLAYER),
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, FLAYER, 1),
            ME.has(Zone::Exile, NIGHTHAWK, 1),
            ME.plays(SWAMP),
            ME.casts(REANIMATE),
            Resolve,
            ME.controls(FLAYER, 1),
            ME.life(14),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLAYER),
            THEM.chooses(DecisionKind::Blocker, WALL),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(20),
            ME.life(14),
        ]),
    // The copy was cast as Clone, and delved nothing.
    READY
        .titled("a Clone of Soulflayer has nothing from what the original delved")
        .interaction(&[CLONE])
        .battlefield(P0, &[SWAMP, SWAMP, OTHER_WALL])
        .graveyard(P0, WITH_NIGHTHAWK)
        .battlefield(P1, &[ISLAND; 4])
        .hand(P1, &[CLONE])
        .actions(&[
            ME.casts(FLAYER),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(CLONE),
            Resolve,
            THEM.picks_up_to(FLAYER),
            THEM.controls(FLAYER, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(FLAYER),
            ME.chooses(DecisionKind::Blocker, OTHER_WALL),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(4, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.life(20),
        ]),
    // Control changes, and the object is still the one that the spell became.
    READY
        .titled("a stolen Soulflayer keeps what it delved for its new controller")
        .interaction(&[STEAL])
        .battlefield(P0, &[SWAMP, SWAMP, OTHER_WALL])
        .graveyard(P0, WITH_NIGHTHAWK)
        .battlefield(P1, &[ISLAND; 4])
        .hand(P1, &[STEAL])
        .actions(&[
            ME.casts(FLAYER),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STEAL),
            THEM.targets(FLAYER),
            Resolve,
            THEM.controls(FLAYER, 1),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(FLAYER),
            advance_to(4, TurnStep::PostcombatMain),
            ME.life(16),
            THEM.life(24),
        ]),
    // The third player's graveyard is no part of the payment, and their creatures can't block it.
    READY
        .titled("Soulflayer attacks a third player with the keywords it delved")
        .seats(3)
        .interaction(&[AKROMA])
        .graveyard(P0, &[AKROMA, SWAMP, SWAMP, SWAMP])
        .graveyard(P2, &[NIGHTHAWK])
        .permanents(P2, &[Permanent::new(WALL)])
        .actions(&[
            ME.casts(FLAYER),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLAYER),
            ME.answers(
                DecisionKind::AttackTarget,
                Pick::Player {
                    player: OTHER.seat(),
                },
            ),
            advance_to(1, TurnStep::PostcombatMain),
            OTHER.life(16),
            ME.life(20),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(FLAYER, DELVED)];
