// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Sliver {2}{B}
//! Creature — Sliver Spirit, 2/2
//!
//! All Sliver creatures have "{2}: This creature gets +1/+1 until end of turn."
// End of the generated card header.
// Phase draft 6951bc2ee1d2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralSliver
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
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
