// Generated from the card store by `just card header`: notes go below the end marker.
//! Donatello's Technique {2}{U}
//! Sorcery
//!
//! Sneak {U} (You may cast this spell for {U} if you also return an unblocked attacker you control
//! to hand during the declare blockers step.)
//! Draw two cards.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DonatellosTechnique
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{U}"))])
    .card();
