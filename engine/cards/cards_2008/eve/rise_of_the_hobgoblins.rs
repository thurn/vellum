// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise of the Hobgoblins {R/W}{R/W}
//! Enchantment
//!
//! When this enchantment enters, you may pay {X}. If you do, create X 1/1 red and white Goblin
//! Soldier creature tokens.
//! {R/W}: Red creatures and white creatures you control gain first strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::GoblinSoldierToken.card();

pub static CARD: CardDef = Printed::RiseOfTheHobgoblins
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{X}")),
            if_then(
                if_you_do(),
                &create_tokens_arriving(you(), &SOLDIER, Amount::X, Arrival::NONE),
            ),
        ])),
        Ability::activated(Cost::mana(mana("{R/W}"))).effect(&modify(
            permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::WHITE)]),
            ])),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&SOLDIER]);
