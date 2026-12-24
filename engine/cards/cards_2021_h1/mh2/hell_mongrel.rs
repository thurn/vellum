// Generated from the card store by `just card header`: notes go below the end marker.
//! Hell Mongrel {3}{B}
//! Creature — Nightmare Dog, 4/3
//!
//! Discard a card: This creature gets +1/+1 until end of turn.
//! Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 2310532df28f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellMongrel
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{2}{B}"))])
    .card();
