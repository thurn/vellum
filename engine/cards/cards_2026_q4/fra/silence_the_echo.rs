// Generated from the card store by `just card header`: notes go below the end marker.
//! Silence the Echo {1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature or planeswalker or pay {3}.
//! Destroy target creature or planeswalker.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilenceTheEcho
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&destroy(target()))])
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
        ]))),
        Cost::mana(ManaCost::generic(3)),
    ])])
    .card();
