// Generated from the card store by `just card header`: notes go below the end marker.
//! Notorious Assassin {3}{B}
//! Creature — Human Spellshaper Assassin, 2/2
//!
//! {2}{B}, {T}, Discard a card: Destroy target nonblack creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread bff6c9429945, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NotoriousAssassin
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ]),
    ))
    .effect(&destroy_without_regeneration(target()))])
    .card();
