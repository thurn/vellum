// Generated from the card store by `just card header`: notes go below the end marker.
//! Sabin, Master Monk {4}{R}
//! Legendary Creature — Human Noble Monk, 4/3
//!
//! Double strike
//! Blitz—{2}{R}{R}, Discard a card. (If you cast this spell for its blitz cost, it gains haste and
//! "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
//! You may cast this card from your graveyard using its blitz ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SabinMasterMonk
    .keywords(Keywords::DOUBLE_STRIKE)
    .casting(&[CastingOption::Blitz {
        cost: mana("{2}{R}{R}"),
        parts: &[CostPart::discard(Filter::Any)],
    }])
    .abilities(&[
        Ability::blitz(),
        Ability::BLITZ_DRAW,
        Ability::cast_self_using(Zone::Graveyard, OptionKind::Blitz),
    ])
    .card();
