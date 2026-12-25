// Generated from the card store by `just card header`: notes go below the end marker.
//! Defabricate {1}{U}
//! Instant
//!
//! Choose one —
//! • Counter target artifact or enchantment spell. If that spell is countered this way, exile it
//! instead of putting it into its owner's graveyard.
//! • Counter target activated or triggered ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Defabricate
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &counter_and_exile(target()),
            &[TargetSpec::one(
                TargetKind::Spell,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            )],
        ),
        Mode::new(&counter(target()), &[TargetSpec::ability()]),
    ]))])
    .card();
