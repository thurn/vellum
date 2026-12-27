// Generated from the card store by `just card header`: notes go below the end marker.
//! Spear of Heliod {1}{W}{W}
//! Legendary Enchantment Artifact
//!
//! Creatures you control get +1/+1.
//! {1}{W}{W}, {T}: Destroy target creature that dealt damage to you this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpearOfHeliod
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{1}{W}{W}"), &[CostPart::TAP]))
            .targeting(&[TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::DealtDamageToYouThisTurn,
            ]))])
            .effect(&destroy(target())),
    ])
    .card();
