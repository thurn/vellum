// Generated from the card store by `just card header`: notes go below the end marker.
//! La'An Noonien-Singh, Security {2}{R}{R}
//! Legendary Creature — Human Soldier, 4/3
//!
//! Whenever you attack while creatures you control have total power 8 or greater, target creature
//! can't block this turn.
// End of the generated card header.
// Provisional (unread a61efc32eacd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaanNoonienSinghSecurity
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .triggers_while(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();
