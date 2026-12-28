// Generated from the card store by `just card header`: notes go below the end marker.
//! Trouble in Pairs {2}{W}{W}
//! Enchantment
//!
//! If an opponent would begin an extra turn, that player skips that turn instead.
//! Whenever an opponent attacks you with two or more creatures, draws their second card each turn,
//! or casts their second spell each turn, you draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SECOND_SPELL: Trigger =
    Trigger::casts(Players::EachOpponent, Filter::Any).numbered(CastNumber::ByCaster(2));
const SECOND_DRAW: Trigger = Trigger::draws_nth(Players::EachOpponent, 2).also(&SECOND_SPELL);
const ANY_PAIR: Trigger = Trigger::attack_with(
    Players::EachOpponent,
    creature(),
    Declared::at_least(2).at_you(),
)
.also(&SECOND_DRAW);

pub static CARD: CardDef = Printed::TroubleInPairs
    .abilities(&[
        Ability::replacing(&Replacement::skips_extra_turns(Players::EachOpponent)),
        Ability::triggered(&ANY_PAIR).effect(&draw(you(), 1)),
    ])
    .card();
