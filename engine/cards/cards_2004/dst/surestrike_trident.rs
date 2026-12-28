// Generated from the card store by `just card header`: notes go below the end marker.
//! Surestrike Trident {2}
//! Artifact — Equipment
//!
//! Equipped creature has first strike and "{T}, Unattach Surestrike Trident: This creature deals
//! damage equal to its power to target player or planeswalker."
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurestrikeTrident
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{4}")),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::unattach_granter(),
    ]))
    .target(&TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::target(vellum_card::SpecIx::new(0)),
        amount: Amount::Power(this()),
    })])
    .card();
