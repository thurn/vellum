//! A spell whose additional cost sacrifices exactly the X its caster announces
//! ([`vellum_card::CostPart::sacrifice_x`]), and whose targets that X counts ([CR 107.3a]): "If a
//! spell or activated ability has a mana cost, alternative cost, additional cost, and/or
//! activation cost with an {X}, [-X], or X in it, and the value of X isn't defined by the text of
//! that spell or ability, the controller of that spell or ability chooses and announces the value
//! of X as part of casting the spell or activating the ability."
//!
//! X is announced first, then the targets, and the permanents are sacrificed as the cost is paid
//! (see CR 601.2b, CR 601.2c and CR 601.2h). So a creature may be both a target and a payment.
//!
//! [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names::{
    BALDUVIAN_BEARS as OTHER_BEARS, ELIMINATE_THE_COMPETITION as ELIMINATE,
    FALCO_SPARA_PACTWEAVER as FALCO, GRIZZLY_BEARS as BEARS, HARROWING_JOURNEY as JOURNEY,
    INVASION_OF_SEGOVIA as CAETUS, ISLAND, MAHAMOTI_DJINN as DJINN, OMNISCIENCE,
    PHYREXIAN_TOWER as TOWER, SAVANNAH_LIONS as LIONS, SWAMP, TWINCAST,
};

/// Player 0 casts the spell with `costs`.
const fn casts_with(costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card: ELIMINATE,
        face: FaceIx::FRONT,
        costs,
    }
}

const BOUNDS: &[Scenario] = &[
    Scenario::new("Eliminate the Competition sacrifices two creatures to destroy two")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, BEARS, LIONS])
        .battlefield(P1, &[OTHER_BEARS, DJINN])
        .hand(P0, &[ELIMINATE])
        .actions(&[
            ME.casts(ELIMINATE),
            // Four creatures could be targets, and two can be sacrificed.
            ME.deciding(DecisionKind::X, 3),
            ME.x(2),
            ME.targets(OTHER_BEARS),
            ME.targets(DJINN),
            ME.picks(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, LIONS, 1),
            Resolve,
            THEM.has(Zone::Graveyard, OTHER_BEARS, 1),
            THEM.has(Zone::Graveyard, DJINN, 1),
        ]),
    Scenario::new("Eliminate the Competition with X 0 sacrifices and destroys nothing")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, BEARS])
        .battlefield(P1, &[DJINN])
        .hand(P0, &[ELIMINATE])
        .actions(&[
            ME.casts(ELIMINATE),
            ME.x(0),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(DJINN, 1),
            ME.has(Zone::Graveyard, ELIMINATE, 1),
        ]),
    // X can only be 0, so it is not asked.
    Scenario::new("Eliminate the Competition can be cast with no creature to sacrifice")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[DJINN])
        .hand(P0, &[ELIMINATE])
        .actions(&[
            ME.casts(ELIMINATE),
            Resolve,
            THEM.controls(DJINN, 1),
            ME.has(Zone::Graveyard, ELIMINATE, 1),
        ]),
];

/// "If you somehow cast Eliminate the Competition without paying its mana cost, you'll still choose
/// a value for X and sacrifice X creatures" (ruling, September 20, 2016).
const FOR_FREE: &[Scenario] =
    &[
        Scenario::new("Eliminate the Competition cast for free still sacrifices X creatures")
            .interaction(&[OMNISCIENCE])
            .battlefield(P0, &[OMNISCIENCE, BEARS])
            .battlefield(P1, &[DJINN])
            .hand(P0, &[ELIMINATE])
            .actions(&[
                casts_with(Castings::FREE),
                ME.x(1),
                ME.targets(DJINN),
                ME.has(Zone::Graveyard, BEARS, 1),
                Resolve,
                THEM.has(Zone::Graveyard, DJINN, 1),
            ]),
    ];

/// A creature sacrificed for mana is not there to be sacrificed for X. Mana abilities come first
/// ([CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g)): "Mana abilities must be
/// activated before costs are paid."
const BESIDE_MANA: &[Scenario] = &[
    Scenario::new("The only creature makes the last of the mana, so X is 0")
        .interaction(&[TOWER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, TOWER, LIONS])
        .battlefield(P1, &[DJINN])
        .hand(P0, &[ELIMINATE])
        .actions(&[
            ME.casts(ELIMINATE),
            ME.has(Zone::Graveyard, LIONS, 1),
            Resolve,
            THEM.controls(DJINN, 1),
        ]),
    Scenario::new("One of two creatures makes the last of the mana, so X is at most 1")
        .interaction(&[TOWER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, TOWER, LIONS, BEARS])
        .battlefield(P1, &[DJINN])
        .hand(P0, &[ELIMINATE])
        .actions(&[ME.casts(ELIMINATE), ME.deciding(DecisionKind::X, 2)]),
];

/// What Caetus is called while its back face is up.
const CAETUS_FACE: &str = "Caetus, Sea Tyrant of Segovia";

/// Phyrexian Tower beside convoke, which Caetus, Sea Tyrant of Segovia gives noncreature spells.
/// The Tower's mana ability may be activated as the spell is cast
/// ([CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g)): "the player then has a
/// chance to activate mana abilities". The creature it sacrifices is then not there to be tapped
/// for convoke (see CR 702.51a).
const BESIDE_CONVOKE: &[Scenario] = &[
    // The Tower makes {B}{B} of the tapped Lions, and the other three creatures pay {3}.
    Scenario::new("a tapped creature makes mana for a spell that three others convoke")
        .interaction(&[TOWER, CAETUS])
        .permanents(
            P0,
            &[
                Permanent::new(CAETUS).transformed(),
                Permanent::new(LIONS).tapped(),
            ],
        )
        .battlefield(P0, &[TOWER, BEARS, OTHER_BEARS])
        .hand(P0, &[JOURNEY])
        .library(P1, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(JOURNEY),
            ME.targets_player(THEM),
            // Mana can't pay the rest yet, so there is no way to end the choice.
            ME.deciding(DecisionKind::ManaPayment, 3),
            ME.chooses(DecisionKind::ManaPayment, BEARS),
            ME.chooses(DecisionKind::ManaPayment, OTHER_BEARS),
            // The third creature and then the Lions for the Tower are each the one way left.
            ME.tapped(CAETUS_FACE, 1),
            ME.has(Zone::Graveyard, LIONS, 1),
            ME.controls(BEARS, 1),
            ME.controls(OTHER_BEARS, 1),
            Resolve,
            THEM.has(Zone::Hand, SWAMP, 3),
        ]),
    // One creature too few: whichever the Tower takes, the other two and {B}{B} pay only four.
    Scenario::new("a creature sacrificed for mana can't convoke the same spell")
        .interaction(&[TOWER, CAETUS])
        .permanents(P0, &[Permanent::new(CAETUS).transformed()])
        .battlefield(P0, &[TOWER, BEARS, OTHER_BEARS])
        .hand(P0, &[JOURNEY])
        .actions(&[Action::Assert {
            assertion: Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: JOURNEY,
                available: false,
            },
        }]),
];

const X_BESIDE_CONVOKE: &[Scenario] = &[
    // With X 3 every creature is sacrificed as the cost is paid, so the Tower can take none of them
    // and makes {C}. With the Swamps that is one mana too few, so a creature must convoke.
    Scenario::new("the Tower leaves the creatures that X counts, and one of them convokes")
        .interaction(&[TOWER, CAETUS])
        .permanents(P0, &[Permanent::new(CAETUS).transformed()])
        .battlefield(P0, &[TOWER, SWAMP, SWAMP, SWAMP, LIONS, BEARS])
        .battlefield(P1, &[OTHER_BEARS, DJINN])
        .hand(P0, &[ELIMINATE])
        .actions(&[
            ME.casts(ELIMINATE),
            ME.deciding(DecisionKind::X, 4),
            ME.x(3),
            ME.targets(OTHER_BEARS),
            ME.targets(DJINN),
            ME.targets(BEARS),
            // Any of the three creatures, and no way to end the choice.
            ME.deciding(DecisionKind::ManaPayment, 3),
            ME.chooses(DecisionKind::ManaPayment, LIONS),
            ME.answers(DecisionKind::ManaPayment, Pick::Done),
            // All three are sacrificed, in the order they are chosen.
            ME.picks(BEARS),
            ME.picks(LIONS),
            ME.has(Zone::Graveyard, LIONS, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, CAETUS, 1),
            Resolve,
            THEM.has(Zone::Graveyard, OTHER_BEARS, 1),
            THEM.has(Zone::Graveyard, DJINN, 1),
        ]),
];

/// Falco Spara lets its controller cast the spell from their library by removing a counter from a
/// creature too. The one creature with a counter can't be sacrificed before that part is paid.
const BESIDE_ANOTHER_PART: &[Scenario] =
    &[
        Scenario::new("X leaves the creature whose counter the cast from the library takes")
            .interaction(&[FALCO])
            .permanents(
                P0,
                &[Permanent::new(FALCO).counters(CounterKind::Shield, 1)],
            )
            .battlefield(P0, &[BEARS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
            .battlefield(P1, &[OTHER_BEARS, DJINN])
            .library(P0, &[ELIMINATE, SWAMP])
            .actions(&[
                casts_with(Castings::NONE.with_added_way(0)),
                ME.deciding(DecisionKind::X, 2),
                ME.x(1),
                ME.targets(DJINN),
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.counters(FALCO, CounterKind::Shield, 0),
                Resolve,
                THEM.has(Zone::Graveyard, DJINN, 1),
                ME.controls(FALCO, 1),
            ]),
    ];

/// The targets are chosen before the cost is paid, and an illegal one is not affected
/// ([CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)): "If all its targets, for
/// every instance of the word “target,” are now illegal, the spell or ability doesn't resolve."
const TARGETS_THAT_PAY: &[Scenario] = &[
    Scenario::new("A target sacrificed for Eliminate the Competition leaves the other one")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, BEARS, LIONS])
        .battlefield(P1, &[DJINN])
        .hand(P0, &[ELIMINATE])
        .actions(&[
            ME.casts(ELIMINATE),
            ME.x(2),
            ME.targets(BEARS),
            ME.targets(DJINN),
            ME.picks(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, LIONS, 1),
            Resolve,
            THEM.has(Zone::Graveyard, DJINN, 1),
        ]),
    Scenario::new("Eliminate the Competition does nothing once its only target is sacrificed")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, BEARS])
        .battlefield(P1, &[DJINN])
        .hand(P0, &[ELIMINATE])
        .actions(&[
            ME.casts(ELIMINATE),
            ME.x(1),
            ME.targets(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            THEM.controls(DJINN, 1),
            ME.has(Zone::Graveyard, ELIMINATE, 1),
        ]),
];

/// A copy keeps the announced X and its number of targets, and nothing is paid for it
/// ([CR 707.10](https://yawgatog.com/resources/magic-rules/#R70710)): "A copy of a spell or
/// ability copies both the characteristics of the spell or ability and all decisions made for
/// it, including modes, targets, the value of X, and additional or alternative costs."
const COPIED: &[Scenario] =
    &[
        Scenario::new("A copy of Eliminate the Competition sacrifices nothing")
            .interaction(&[TWINCAST])
            .battlefield(
                P0,
                &[
                    SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, ISLAND, ISLAND, BEARS, LIONS,
                ],
            )
            .battlefield(P1, &[OTHER_BEARS, DJINN])
            .hand(P0, &[ELIMINATE, TWINCAST])
            .actions(&[
                ME.casts(ELIMINATE),
                ME.x(1),
                ME.targets(OTHER_BEARS),
                ME.picks(BEARS),
                ME.casts(TWINCAST),
                Resolve,
                ME.targets(DJINN),
                Resolve,
                THEM.has(Zone::Graveyard, DJINN, 1),
                ME.controls(LIONS, 1),
                Resolve,
                THEM.has(Zone::Graveyard, OTHER_BEARS, 1),
                ME.controls(LIONS, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ELIMINATE, BOUNDS),
    (ELIMINATE, FOR_FREE),
    (ELIMINATE, BESIDE_MANA),
    (JOURNEY, BESIDE_CONVOKE),
    (ELIMINATE, X_BESIDE_CONVOKE),
    (ELIMINATE, BESIDE_ANOTHER_PART),
    (ELIMINATE, TARGETS_THAT_PAY),
    (ELIMINATE, COPIED),
];
