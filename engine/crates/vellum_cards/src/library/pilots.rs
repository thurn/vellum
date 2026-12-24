//! Creatures that saddle Mounts and crew Vehicles with more than their power
//! ([`vellum_card::Governed::CrewsWith`], [CR 609.4], [CR 702.122a]), and the tally of the
//! permanents a filter accepts that entered this turn
//! ([`vellum_card::Tally::EnteredMatching`]).
//!
//! [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
//! [CR 702.122a]: https://yawgatog.com/resources/magic-rules/#R702122a

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props, tokens};

/// A 1/1 that crews as though its power were 2 greater.
const DIVER: &str = names::DYNAMITE_DIVER;
/// A 0/4 that crews with its toughness and untaps the first time it becomes tapped on its
/// controller's turn.
const ACE: &str = names::INTERFACE_ACE;
/// "{T}: Create X Pilot tokens, where X is the number of Mounts and/or Vehicles that entered
/// the battlefield under your control this turn."
const COORDINATOR: &str = names::CLOUDSPIRE_COORDINATOR;
/// Vehicles with crew 3, 4, 5 and 6. The last costs {1}.
const CREW_3: &str = names::IRONTREAD_CRUSHER;
const CREW_4: &str = names::ARADARA_EXPRESS;
const CREW_5: &str = names::DEMOLITION_STOMPER;
const CREW_6: &str = names::CONSULATE_DREADNOUGHT;
/// The crew ability of the crew 5 Vehicle, after its static ability.
const CREW_5_INDEX: u8 = 1;
/// A Mount with saddle 3, its second ability. It costs {1}{B}.
const MOUNT: &str = names::CAUSTIC_BRONCO;
const SADDLE: u8 = 1;
/// An artifact creature that costs {0} and is neither a Mount nor a Vehicle.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
/// "All creatures lose all abilities and have base power and toughness 1/1."
const HUMILITY: &str = names::HUMILITY;
/// "Creatures you control get +1/+1."
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
/// "Return target creature or Vehicle to its owner's hand." for {U}.
const BOUNCE: &str = names::BOUNCE_OFF;
/// The Coordinator's ability that creates the tokens.
const MAKE_PILOTS: u8 = 1;
const PILOT: &str = tokens::PILOT_TOKEN;

const RAISED: &[Scenario] = &[
    Scenario::new("Dynamite Diver crews for 3 and stays a 1/1")
        .interaction(&[CREW_3])
        .battlefield(P0, &[DIVER, CREW_3])
        .actions(&[
            ME.activates(CREW_3, 0),
            ME.tapped(DIVER, 1),
            ME.pt(DIVER, 1, 1),
            Resolve,
            ME.creature(CREW_3, true),
        ]),
    Scenario::new("Dynamite Diver alone can't crew for 4")
        .interaction(&[CREW_4])
        .battlefield(P0, &[DIVER, CREW_4])
        // A card to cast keeps the priority with its player.
        .hand(P0, &[THOPTER])
        .actions(&[ME.can_activate(CREW_4, false)]),
    Scenario::new("two Dynamite Divers crew for 6")
        .interaction(&[CREW_6])
        .battlefield(P0, &[DIVER, DIVER, CREW_6])
        .actions(&[
            ME.activates(CREW_6, 0),
            ME.tapped(DIVER, 2),
            Resolve,
            ME.creature(CREW_6, true),
        ]),
    Scenario::new("Dynamite Diver saddles a Mount for 3")
        .interaction(&[MOUNT])
        .battlefield(P0, &[DIVER, MOUNT])
        .actions(&[
            ME.activates(MOUNT, SADDLE),
            ME.tapped(DIVER, 1),
            Resolve,
            stack(0),
        ]),
    // It crews with its power, which is 1.
    Scenario::new("Dynamite Diver without its abilities can't crew for 3")
        .interaction(&[CREW_3, HUMILITY])
        .battlefield(P0, &[DIVER, CREW_3, HUMILITY])
        // A card to cast keeps the priority with its player.
        .hand(P0, &[THOPTER])
        .actions(&[ME.pt(DIVER, 1, 1), ME.can_activate(CREW_3, false)]),
];

const BY_TOUGHNESS: &[Scenario] = &[
    Scenario::new("Interface Ace crews two Vehicles for 4 and 3 in one turn")
        .interaction(&[CREW_3, CREW_4])
        .battlefield(P0, &[ACE, CREW_3, CREW_4])
        .actions(&[
            ME.activates(CREW_4, 0),
            ME.tapped(ACE, 1),
            // Its trigger is above the crew ability.
            stack(2),
            Resolve,
            ME.tapped(ACE, 0),
            Resolve,
            ME.creature(CREW_4, true),
            ME.activates(CREW_3, 0),
            // The other Vehicle is a creature now and could crew too.
            ME.chooses(DecisionKind::ChooseObject, ACE),
            // It triggers only once each turn.
            stack(1),
            ME.tapped(ACE, 1),
            Resolve,
            ME.creature(CREW_3, true),
        ]),
    Scenario::new("Interface Ace crews with a toughness that another card raised to 5")
        .interaction(&[CREW_5, ANTHEM])
        .battlefield(P0, &[ACE, CREW_5, ANTHEM])
        .actions(&[
            ME.pt(ACE, 1, 5),
            ME.activates(CREW_5, CREW_5_INDEX),
            Resolve,
            Resolve,
            ME.creature(CREW_5, true),
        ]),
    Scenario::new("Interface Ace alone can't crew for 5")
        .interaction(&[CREW_5])
        .battlefield(P0, &[ACE, CREW_5])
        // A card to cast keeps the priority with its player.
        .hand(P0, &[THOPTER])
        .actions(&[ME.can_activate(CREW_5, false)]),
    Scenario::new("Interface Ace stays tapped after it crews on the opponent's turn")
        .interaction(&[CREW_4, BOUNCE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ACE, CREW_4, names::ISLAND])
        // An instant to cast keeps the priority with its player.
        .hand(P0, &[BOUNCE])
        .actions(&[
            ME.activates(CREW_4, 0),
            stack(1),
            Resolve,
            ME.creature(CREW_4, true),
            ME.tapped(ACE, 1),
        ]),
];

const ENTERED: &[Scenario] = &[
    Scenario::new("Cloudspire Coordinator counts a Mount and a Vehicle and no other artifact")
        .interaction(&[MOUNT, CREW_6, CREW_3])
        // The Vehicle that was there before the turn doesn't count.
        .battlefield(
            P0,
            &[
                COORDINATOR,
                CREW_3,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[MOUNT, CREW_6, THOPTER])
        .actions(&[
            ME.casts(CREW_6),
            Resolve,
            ME.casts(MOUNT),
            Resolve,
            ME.casts(THOPTER),
            Resolve,
            ME.activates(COORDINATOR, MAKE_PILOTS),
            Resolve,
            ME.controls(PILOT, 2),
            ME.token_pt(PILOT, 1, 1),
        ]),
    Scenario::new("a Vehicle that left and returned counts twice, though it left again")
        .interaction(&[CREW_6, BOUNCE])
        .battlefield(
            P0,
            &[
                COORDINATOR,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[CREW_6, BOUNCE, BOUNCE])
        .actions(&[
            ME.casts(CREW_6),
            Resolve,
            ME.casts(BOUNCE),
            ME.targets(CREW_6),
            Resolve,
            ME.casts(CREW_6),
            Resolve,
            ME.casts(BOUNCE),
            ME.targets(CREW_6),
            Resolve,
            ME.controls(CREW_6, 0),
            ME.activates(COORDINATOR, MAKE_PILOTS),
            Resolve,
            ME.controls(PILOT, 2),
        ]),
    Scenario::new("a Vehicle that entered under an opponent's control doesn't count")
        .interaction(&[CREW_6])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[COORDINATOR])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[CREW_6])
        .actions(&[
            THEM.casts(CREW_6),
            Resolve,
            THEM.controls(CREW_6, 1),
            THEM.passes(),
            ME.activates(COORDINATOR, MAKE_PILOTS),
            stack(0),
            ME.controls(PILOT, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(DIVER, RAISED), (ACE, BY_TOUGHNESS), (COORDINATOR, ENTERED)];
