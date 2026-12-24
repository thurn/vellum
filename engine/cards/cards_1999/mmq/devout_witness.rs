// Generated from the card store by `just card header`: notes go below the end marker.
//! Devout Witness {2}{W}
//! Creature — Human Spellshaper, 2/2
//!
//! {1}{W}, {T}, Discard a card: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread cb12e9e48b0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevoutWitness
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{W}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();
