// Generated from the card store by `just card header`: notes go below the end marker.
//! Riders of Rohan {3}{R}{W}
//! Creature — Human Knight, 4/4
//!
//! When this creature enters, create two 2/2 red Human Knight creature tokens with trample and
//! haste.
//! Dash {4}{R}{W} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread ef3cf9ce9b96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Riders of Rohan
static HUMAN_KNIGHT: CardDef = Token::HumanKnightToken
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();

pub static CARD: CardDef = Printed::RidersOfRohan
    .abilities(&[
        when_enters(&create_tokens(you(), &HUMAN_KNIGHT, 2)),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{4}{R}{W}"))])
    .card()
    .creating(&[&HUMAN_KNIGHT]);
