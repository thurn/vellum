// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Calmer {2}{G}{G}
//! Creature — Insect Druid, 2/3
//!
//! {G}, {T}, Sacrifice this creature: Destroy target enchantment.
//! Threshold — This creature gets +1/+1 as long as there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 392e715c25fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoCalmer
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
