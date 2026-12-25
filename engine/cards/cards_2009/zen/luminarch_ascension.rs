// Generated from the card store by `just card header`: notes go below the end marker.
//! Luminarch Ascension {1}{W}
//! Enchantment
//!
//! At the beginning of each opponent's end step, if you didn't lose life this turn, you may put a
//! quest counter on this enchantment. (Damage causes loss of life.)
//! {1}{W}: Create a 4/4 white Angel creature token with flying. Activate only if this enchantment
//! has four or more quest counters on it.
// End of the generated card header.
// Provisional (unread 7e39081683c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Luminarch Ascension
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LuminarchAscension
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachOpponent))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Quest),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&create_tokens(you(), &ANGEL, 1)),
    ])
    .card()
    .creating(&[&ANGEL]);
