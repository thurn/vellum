// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodbraid Challenger {3}{R}{G}
//! Creature — Elf Berserker, 4/3
//!
//! Cascade
//! Haste
//! Escape—{3}{R}{G}, Exile three other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (unread 366927f5483f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodbraidChallenger
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::cascade(), Ability::escape()])
    .casting(&[CastingOption::Escape {
        cost: mana("{3}{R}{G}"),
        parts: &[CostPart::exile_other(3, Zone::Graveyard, Filter::Any)],
    }])
    .card();
