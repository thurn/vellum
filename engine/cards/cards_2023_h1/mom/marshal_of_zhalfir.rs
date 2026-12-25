// Generated from the card store by `just card header`: notes go below the end marker.
//! Marshal of Zhalfir {W}{U}
//! Creature — Human Knight, 2/2
//!
//! Other Knights you control get +1/+1.
//! {W}{U}, {T}: Tap another target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshalOfZhalfir
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Knight),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{W}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&Effect::Tap(target())),
    ])
    .card();

