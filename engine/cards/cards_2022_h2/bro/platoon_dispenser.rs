// Generated from the card store by `just card header`: notes go below the end marker.
//! Platoon Dispenser {5}
//! Artifact Creature — Construct, 4/6
//!
//! At the beginning of your end step, if you control two or more other creatures, draw a card.
//! {3}{W}: Create a 1/1 colorless Soldier artifact creature token.
//! Unearth {2}{W}{W}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Platoon Dispenser
static SOLDIER: CardDef = Token::SoldierTokenC.card();

/// "You control two or more other creatures".
const TWO_OTHERS: Condition = Condition::Compare(
    Amount::Count(&Objects::Other(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])))),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::PlatoonDispenser
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&TWO_OTHERS)
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&create_tokens(you(), &SOLDIER, 1)),
        Ability::unearth(mana("{2}{W}{W}"), 3),
        Ability::unearth_exile(),
    ])
    .card()
    .creating(&[&SOLDIER]);
