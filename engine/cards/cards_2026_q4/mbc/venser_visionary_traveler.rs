// Generated from the card store by `just card header`: notes go below the end marker.
//! Venser, Visionary Traveler {3}{W}{U}
//! Legendary Planeswalker — Venser, loyalty 4
//!
//! Each nontoken creature you control that wasn't cast from your hand enters with two additional
//! +1/+1 counters on it.
//! +1: Exile up to one other target permanent you control. At the beginning of the next end step,
//! return that card to the battlefield under its owner's control.
//! −2: For each opponent, return up to one target nonland permanent that player controls to its
//! owner's hand.
//! Venser, Visionary Traveler can be your commander.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN_CREATURE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Token),
    Filter::Whose(&Players::You),
]);

const OTHER_PERMANENT_YOU_CONTROL: Filter = Filter::Whose(&Players::You);

const OPPONENT_NONLAND_PERMANENT: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::VenserVisionaryTraveler
    .abilities(&[
        Ability::replacing(&Replacement::enters_not_cast_with_counters(
            &NONTOKEN_CREATURE_YOU_CONTROL,
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::loyalty(1))
            .target(
                &TargetSpec::up_to(1, TargetKind::Permanent, OTHER_PERMANENT_YOU_CONTROL).other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(2, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&put_onto_battlefield(&onto_battlefield(carried_object()))),
        Ability::activated(Cost::loyalty(-2))
            .target(
                &TargetSpec::up_to(1, TargetKind::Permanent, OPPONENT_NONLAND_PERMANENT)
                    .for_each_opponent(),
            )
            .effect(&return_to_hand(target())),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VENSER: &str = Card::VenserVisionaryTraveler;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("creature cast from hand enters with no extra counters")
            .battlefield(P0, &[VENSER, Card::Forest, Card::Forest])
            .hand(P0, &[BEARS])
            .actions(&[ME.casts(BEARS), Resolve, ME.controls(BEARS, 1)]),
        Scenario::new("creature flickered by Venser enters with two +1/+1 counters")
            .battlefield(P0, &[VENSER, BEARS])
            .actions(&[
                ME.activates(VENSER, 1),
                ME.target_count(1),
                Resolve,
                ME.controls(BEARS, 0),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(BEARS, 1),
                ME.counters(BEARS, CounterKind::PlusOne, 2),
            ]),
    ];
}
