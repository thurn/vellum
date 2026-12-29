// Generated from the card store by `just card header`: notes go below the end marker.
//! Minion Missile {1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature or discard a card.
//! Destroy target creature. Minion Missile deals 2 damage to that creature's controller.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinionMissile
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::sacrifice(creature())]),
        Cost::of_parts(&[CostPart::discard(Filter::Any)]),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            deal_damage_to(controller_of(target()), 2),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
