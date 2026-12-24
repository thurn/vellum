// Generated from the card store by `just card header`: notes go below the end marker.
//! Splinter's Technique {3}{B}
//! Sorcery
//!
//! Sneak {1}{B} (You may cast this spell for {1}{B} if you also return an unblocked attacker you
//! control to hand during the declare blockers step.)
//! Search your library for a card, put that card into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 21688391c8ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplintersTechnique
    .abilities(&[Ability::spell().effect(&search(you(), Filter::Any, Found::ToHand))])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{1}{B}"))])
    .card();
