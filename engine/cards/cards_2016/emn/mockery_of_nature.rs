// Generated from the card store by `just card header`: notes go below the end marker.
//! Mockery of Nature {9}
//! Creature — Eldrazi Beast, 6/5
//!
//! Emerge {7}{G} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When you cast this spell, you may destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MockeryOfNature
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .casting(&[CastingOption::emerge(
        mana("{7}{G}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card();
