// Generated from the card store by `just card header`: notes go below the end marker.
//! Armor Sliver {2}{W}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures have "{2}: This creature gets +0/+1 until end of turn."
// End of the generated card header.
// Provisional (unread dd34ef7e2307, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmorSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
