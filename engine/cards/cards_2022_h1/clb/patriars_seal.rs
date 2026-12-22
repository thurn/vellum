// Generated from the card store by `just card header`: notes go below the end marker.
//! Patriar's Seal {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {1}, {T}: Untap target legendary creature you control.
// End of the generated card header.
// Phase draft 9dd5f4d01989: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatriarsSeal
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();
