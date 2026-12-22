// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogis's Favor {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/-1.
//! Escape—{2}{B}, Exile two other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Phase draft aad2ddd677a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MogissFavor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, -1)],
        }),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{2}{B}"),
        parts: &[CostPart::exile_other(2, Zone::Graveyard, Filter::Any)],
    }])
    .card();
