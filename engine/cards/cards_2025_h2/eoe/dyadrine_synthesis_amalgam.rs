// Generated from the card store by `just card header`: notes go below the end marker.
//! Dyadrine, Synthesis Amalgam {X}{G}{W}
//! Legendary Artifact Creature — Construct, 0/1
//!
//! Trample
//! Dyadrine enters with a number of +1/+1 counters on it equal to the amount of mana spent to cast
//! it.
//! Whenever you attack, you may remove a +1/+1 counter from each of two creatures you control. If
//! you do, draw a card and create a 2/2 colorless Robot artifact creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ROBOT: CardDef = Token::RobotTokenC22.card();

/// The creatures a +1/+1 counter can come off.
const COUNTERED: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::WithCounter(Some(CounterKind::PlusOne)),
    ]),
};

pub static CARD: CardDef = Printed::DyadrineSynthesisAmalgam
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
        )),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&if_then(
            Condition::Compare(
                Amount::Count(&COUNTERED),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            &sequence(&[
                may(
                    you(),
                    &sequence(&[
                        choose_cards_among(you(), COUNTERED, 2),
                        remove_counters(those(), CounterKind::PlusOne, 1),
                    ]),
                ),
                if_then(
                    if_you_do(),
                    &sequence(&[draw(you(), 1), create_tokens(you(), &ROBOT, 1)]),
                ),
            ]),
        )),
    ])
    .card()
    .creating(&[&ROBOT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
