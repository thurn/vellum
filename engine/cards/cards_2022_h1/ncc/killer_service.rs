// Generated from the card store by `just card header`: notes go below the end marker.
//! Killer Service {2}{G}
//! Enchantment
//!
//! When this enchantment enters, create a number of Food tokens equal to the number of opponents
//! you have. (They're artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! At the beginning of your end step, you may pay {2} and sacrifice a token. If you do, create a
//! 4/4 green Rhino Warrior creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
// Token printings as made by: Killer Service
static RHINO: CardDef = Token::RhinoWarriorToken.card();

pub static CARD: CardDef = Printed::KillerService
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &FOOD,
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Arrival::NONE,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(mana("{2}"), &[CostPart::sacrifice(Filter::Token)]),
            ),
            if_then(if_you_do(), &create_tokens(you(), &RHINO, 1)),
        ])),
    ])
    .card()
    .creating(&[&FOOD, &RHINO]);
