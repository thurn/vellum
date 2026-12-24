// Generated from the card store by `just card header`: notes go below the end marker.
//! Scuttling Sliver {2}{U}
//! Creature — Sliver Trilobite, 2/2
//!
//! Sliver creatures you control have "{2}: Untap this creature."
// End of the generated card header.
// Provisional (unread aedb793a607c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScuttlingSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::mana(mana("{2}"))).effect(&Effect::Untap(this()))])
    .card();
