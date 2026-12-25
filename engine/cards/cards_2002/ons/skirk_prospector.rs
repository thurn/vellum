// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirk Prospector {R}
//! Creature — Goblin, 1/1
//!
//! Sacrifice a Goblin: Add {R}.
// End of the generated card header.
// Provisional (unread e94d1ec6f209, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkirkProspector
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Goblin))]),
        ManaSet::one(ManaColor::Red),
    )])
    .card();
