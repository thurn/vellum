// Generated from the card store by `just card header`: notes go below the end marker.
//! Wellgabber Apothecary {4}{W}
//! Creature — Merfolk Cleric, 2/3
//!
//! {1}{W}: Prevent all damage that would be dealt to target tapped Merfolk or Kithkin creature this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WellgabberApothecary
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Tapped,
                ]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Kithkin),
                    Filter::Tapped,
                ]),
            ]),
        ))
        .effect(&prevent_damage(
            Recipients::Permanents(target()),
            Prevention::All,
            None,
            PreventSide::To,
            false,
        ))])
    .card();
