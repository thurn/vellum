// Generated from the card store by `just card header`: notes go below the end marker.
//! Poultice Sliver {2}{W}
//! Creature — Sliver, 2/2
//!
//! All Slivers have "{2}, {T}: Regenerate target Sliver." (The next time that Sliver would be
//! destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread b0b0bdb3cdd4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoulticeSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Sliver),
            ))
            .effect(&regenerate(target()))],
    )
    .card();
