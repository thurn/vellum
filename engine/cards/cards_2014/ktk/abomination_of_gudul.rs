// Generated from the card store by `just card header`: notes go below the end marker.
//! Abomination of Gudul {3}{B}{G}{U}
//! Creature — Horror, 3/4
//!
//! Flying
//! Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard
//! a card.
//! Morph {2}{B}{G}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its morph cost.)
// End of the generated card header.
// Provisional (unread 3540f965529c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbominationOfGudul
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{B}{G}{U}")))])
    .card();
