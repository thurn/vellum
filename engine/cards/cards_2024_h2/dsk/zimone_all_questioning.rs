// Generated from the card store by `just card header`: notes go below the end marker.
//! Zimone, All-Questioning {1}{G}{U}
//! Legendary Creature — Human Wizard, 1/1
//!
//! At the beginning of your end step, if a land entered the battlefield under your control this
//! turn and you control a prime number of lands, create Primo, the Indivisible, a legendary 0/0
//! green and blue Fractal creature token, then put that many +1/+1 counters on it. (2, 3, 5, 7, 11,
//! 13, 17, 19, 23, 29, and 31 are prime numbers.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

static PRIMO: CardDef = Token::PrimoTheIndivisible.card();

pub static CARD: CardDef = Printed::ZimoneAllQuestioning
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(
                &const {
                    Condition::All(&[
                        Condition::Compare(
                            Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
                            Comparison::AtLeast,
                            Amount::Fixed(1),
                        ),
                        Condition::prime(LANDS),
                    ])
                },
            )
            .effect(&sequence(&[
                create_tokens(you(), &PRIMO, 1),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::PlusOne,
                    count: LANDS,
                },
            ])),
    ])
    .card()
    .creating(&[&PRIMO]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
