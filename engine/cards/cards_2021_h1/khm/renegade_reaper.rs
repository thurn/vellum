// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade Reaper {2}{B}
//! Creature — Angel Berserker, 2/3
//!
//! Flying
//! When this creature enters, mill four cards. If at least one Angel card is milled this way, you
//! gain 4 life. (To mill a card, put the top card of your library into your graveyard.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenegadeReaper
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 4),
        if_then(
            Condition::Compare(
                Amount::Count(&Objects::Matching(
                    &Objects::Milled,
                    Filter::Subtype(Subtype::Angel),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &gain_life(you(), 4),
        ),
    ]))])
    .card();
