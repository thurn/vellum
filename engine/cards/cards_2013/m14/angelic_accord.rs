// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Accord {3}{W}
//! Enchantment
//!
//! At the beginning of each end step, if you gained 4 or more life this turn, create a 4/4 white
//! Angel creature token with flying.
// End of the generated card header.
// Provisional (unread 51d3e829d84f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Angelic Accord
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AngelicAccord
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&create_tokens(you(), &ANGEL, 1)),
    ])
    .card()
    .creating(&[&ANGEL]);
