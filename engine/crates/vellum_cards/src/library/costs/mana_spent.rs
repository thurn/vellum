//! Costs a player pays with something other than mana, mana that may only be spent one way, and
//! effects that read the mana spent to cast a spell ([CR 601.2h]): "The player pays the total
//! cost."
//!
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use crate::{names, props};
use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

const STARFORGE: &str = names::SECLUDED_STARFORGE;
const BRACELET: &str = names::THE_DOMINION_BRACELET;
const ALPHARAEL: &str = names::ALPHARAEL_STONECHOSEN;
const OPERATOR: &str = names::STEELSWARM_OPERATOR;
const UNRAVEL: &str = names::UNRAVEL;
const RECLAIMER: &str = names::ASTELLI_RECLAIMER;
const CAPSULE: &str = names::COURIERS_CAPSULE;
const ROD: &str = names::ROD_OF_RUIN;
const SCIMITAR: &str = props::EQUIPMENT.card;
const ARTIFACT: &str = props::ARTIFACT.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const CREATURE: &str = props::VANILLA.card;
const REMOVAL: &str = props::REMOVAL.card;
const SORCERY: &str = props::SORCERY.card;
const WALKER: &str = props::PLANESWALKER.card;
const JOINER: &str = names::VIRIDIAN_JOINER;
const IMAGE: &str = names::PHANTASMAL_IMAGE;

/// "Tap X untapped artifacts you control" ([CR 107.3a]): X is announced as the ability is
/// activated, and the artifacts are tapped as its cost is paid.
///
/// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
pub const TAP_X: &[Scenario] = &[
    Scenario::new("Tapping X artifacts gives a creature +X/+0")
        .battlefield(
            P0,
            &[
                STARFORGE,
                names::ISLAND,
                names::ISLAND,
                ARTIFACT,
                THOPTER,
                SCIMITAR,
                CREATURE,
            ],
        )
        .actions(&[
            ME.activates(STARFORGE, 1),
            ME.x(2),
            ME.targets(CREATURE),
            ME.picks(ARTIFACT),
            ME.picks(THOPTER),
            Resolve,
            ME.pt(CREATURE, 4, 1),
            ME.tapped(ARTIFACT, 1),
            ME.tapped(THOPTER, 1),
            ME.tapped(SCIMITAR, 0),
            ME.tapped(names::ISLAND, 2),
        ]),
    Scenario::new("Tapping no artifacts is X = 0")
        .battlefield(P0, &[STARFORGE, names::ISLAND, names::ISLAND, CREATURE])
        .actions(&[ME.activates(STARFORGE, 1), Resolve, ME.pt(CREATURE, 2, 1)]),
];

/// "Exile The Dominion Bracelet" in the ability the Equipment grants: it costs {15} less the
/// creature's power, and the Equipment is exiled as it is paid.
pub const EXILE_GRANTER: &[Scenario] = &[
    Scenario::new("The equipped creature exiles the Bracelet to control an opponent's next turn")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                BRACELET,
                CREATURE,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .battlefield(P1, &[names::PLAINS, THOPTER])
        .hand(P1, &[SORCERY])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates(BRACELET, 1),
            Resolve,
            ME.pt(CREATURE, 3, 2),
            // Power 3: {12}, with the twelve Islands the equip cost left.
            Action::activate_granted(P0, CREATURE, 0),
            ME.has(Zone::Exile, BRACELET, 1),
            ME.tapped(names::ISLAND, 13),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            // P0 makes P1's decisions: P1's own sorcery goes at P1's own creature.
            ME.casts(SORCERY),
            ME.targets(THOPTER),
            Resolve,
            THEM.has(Zone::Library, THOPTER, 1),
        ]),
    Scenario::new("The mana abilities are activated before the Bracelet is exiled")
        .interaction(&[JOINER])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                BRACELET,
                JOINER,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .actions(&[
            ME.activates(BRACELET, 1),
            Resolve,
            ME.pt(JOINER, 2, 3),
            // Power 2 makes it {13}: eleven Islands, and two from the Joiner while it wears the
            // Bracelet.
            Action::activate_granted(P0, JOINER, 0),
            ME.has(Zone::Exile, BRACELET, 1),
            ME.tapped(JOINER, 1),
        ]),
];

/// "Ward—Discard a card at random." ([CR 702.21a]) and void's "defending player loses half
/// their life, rounded up".
///
/// [CR 702.21a]: https://yawgatog.com/resources/magic-rules/#R70221a
pub const RANDOM_DISCARD: &[Scenario] = &[
    Scenario::new("The spell's controller discards a card at random for ward")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ALPHARAEL])
        .battlefield(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P1, &[REMOVAL, CREATURE])
        .actions(&[
            THEM.casts(REMOVAL),
            stack(2),
            Resolve,
            THEM.yes(),
            THEM.has(Zone::Graveyard, CREATURE, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, ALPHARAEL, 1),
        ]),
    Scenario::new("Declining ward's random discard counters the spell")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ALPHARAEL])
        .battlefield(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P1, &[REMOVAL, CREATURE])
        .actions(&[
            THEM.casts(REMOVAL),
            stack(2),
            Resolve,
            THEM.no(),
            stack(0),
            THEM.has(Zone::Hand, CREATURE, 1),
            ME.controls(ALPHARAEL, 1),
        ]),
    Scenario::new("Ward counters the spell of a player with no card to discard")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ALPHARAEL])
        .battlefield(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P1, &[REMOVAL])
        .actions(&[
            THEM.casts(REMOVAL),
            stack(2),
            Resolve,
            stack(0),
            ME.controls(ALPHARAEL, 1),
        ]),
    Scenario::new("A creature that left makes the attack take half the life, rounded up")
        .life(P1, 19)
        .battlefield(
            P0,
            &[ALPHARAEL, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .battlefield(P1, &[CREATURE])
        .hand(P0, &[REMOVAL])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ALPHARAEL),
            Resolve,
            THEM.life(9),
        ]),
    Scenario::new("A land that left and a spell that was not warped are not void")
        .interaction(&[names::DIVINATION, names::TERRAMORPHIC_EXPANSE])
        .life(P1, 19)
        .battlefield(
            P0,
            &[
                ALPHARAEL,
                names::TERRAMORPHIC_EXPANSE,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::DIVINATION])
        .library(
            P0,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::PLAINS],
        )
        .actions(&[
            ME.casts(names::DIVINATION),
            Resolve,
            ME.activates(names::TERRAMORPHIC_EXPANSE, 0),
            Resolve,
            ME.picks_up_to(names::PLAINS),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ALPHARAEL),
            // Only Alpharael's three combat damage.
            THEM.life(16),
        ]),
];

/// "Spend this mana only to cast an artifact spell" and "only to activate abilities of artifact
/// sources" ([CR 106.6]).
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
pub const ABILITY_MANA: &[Scenario] = &[
    Scenario::new("Two blue mana activates an artifact's {1}{U} ability and nothing costing {3}")
        .interaction(&[CAPSULE, ROD])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[OPERATOR, CAPSULE, ROD])
        .hand(P0, &[names::ISLAND])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            Action::assert(Assertion::ActivationAvailable {
                player: P0,
                card: ROD,
                available: false,
            }),
            ME.activates(CAPSULE, 0),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 3),
        ]),
    Scenario::new("One blue mana casts a one-mana artifact and no other spell")
        .interaction(&[CAPSULE])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[OPERATOR])
        .hand(P0, &[SCIMITAR, CAPSULE])
        .actions(&[
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: CAPSULE,
                available: false,
            }),
            ME.casts(SCIMITAR),
            Resolve,
            ME.controls(SCIMITAR, 1),
        ]),
    Scenario::new("Its mana casts no creature spell")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[OPERATOR, names::ISLAND])
        .hand(P0, &[CREATURE, names::PLAINS])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: CREATURE,
            available: false,
        })]),
];

/// "If the amount of mana spent to cast that spell was less than its mana value", read of the
/// countered spell as it last was on the stack ([CR 608.2h]).
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const SPENT_ON_COUNTERED: &[Scenario] = &[
    Scenario::new("Countering a warped spell draws a card")
        .interaction(&[RECLAIMER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .hand(P0, &[UNRAVEL])
        .hand(P1, &[RECLAIMER])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::PLAINS, names::PLAINS])
        .actions(&[
            Action::Cast {
                player: P1,
                card: RECLAIMER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.casts(UNRAVEL),
            THEM.has(Zone::Graveyard, RECLAIMER, 1),
            // The card Unravel drew, and the turn's own.
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Countering a spell cast for its full cost draws nothing")
        .interaction(&[RECLAIMER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .battlefield(
            P1,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[UNRAVEL])
        .hand(P1, &[RECLAIMER])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::PLAINS, names::PLAINS])
        .actions(&[
            THEM.casts(RECLAIMER),
            ME.casts(UNRAVEL),
            THEM.has(Zone::Graveyard, RECLAIMER, 1),
            // The turn's own card only.
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "Mana value X or less ..., where X is the amount of mana spent to cast this creature".
pub const SPENT_TARGET: &[Scenario] = &[
    Scenario::new("A copy cast for two returns a card with mana value 2 or less")
        .interaction(&[IMAGE])
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[RECLAIMER])
        .hand(P0, &[IMAGE])
        .graveyard(P0, &[ARTIFACT, WALKER])
        .actions(&[
            ME.casts(IMAGE),
            Resolve,
            ME.picks_up_to(RECLAIMER),
            Resolve,
            ME.controls(ARTIFACT, 1),
        ]),
    Scenario::new("Cast for five, it returns a four-mana planeswalker")
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[RECLAIMER])
        .graveyard(P0, &[WALKER, ARTIFACT, CREATURE, REMOVAL, names::ISLAND])
        .graveyard(P1, &[SCIMITAR])
        .actions(&[
            ME.casts(RECLAIMER),
            Resolve,
            Action::assert(Assertion::Decision {
                player: P0,
                kind: DecisionKind::Target,
                candidates: 2,
            }),
            ME.targets(WALKER),
            Resolve,
            ME.controls(WALKER, 1),
        ]),
    Scenario::new("Warped for three, a four-mana planeswalker is out of reach")
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .hand(P0, &[RECLAIMER])
        .graveyard(P0, &[WALKER, ARTIFACT, SCIMITAR])
        .actions(&[
            Action::Cast {
                player: P0,
                card: RECLAIMER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            Action::assert(Assertion::Decision {
                player: P0,
                kind: DecisionKind::Target,
                candidates: 2,
            }),
            ME.targets(ARTIFACT),
            Resolve,
            ME.controls(ARTIFACT, 1),
        ]),
    Scenario::new("The mana spent is known once it has left the battlefield")
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[RECLAIMER])
        .hand(P1, &[REMOVAL])
        .graveyard(P0, &[WALKER, ARTIFACT])
        .actions(&[
            ME.casts(RECLAIMER),
            Resolve,
            ME.targets(WALKER),
            THEM.casts(REMOVAL),
            Resolve,
            ME.has(Zone::Hand, RECLAIMER, 1),
            ME.controls(WALKER, 1),
        ]),
];
