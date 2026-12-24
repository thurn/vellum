// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Blessing {1}{G}
//! Instant
//!
//! All lands gain shroud until end of turn. (They can't be the targets of spells or abilities.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread 67edacf46c74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudBlessing
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::Types(Types::LAND)),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
