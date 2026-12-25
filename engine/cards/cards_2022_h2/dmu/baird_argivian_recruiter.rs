// Generated from the card store by `just card header`: notes go below the end marker.
//! Baird, Argivian Recruiter {R}{W}
//! Legendary Creature — Human Soldier, 2/2
//!
//! At the beginning of your end step, if you control a creature with power greater than its base
//! power, create a 1/1 white Soldier creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::BairdArgivianRecruiter
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    power_above_base(),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
