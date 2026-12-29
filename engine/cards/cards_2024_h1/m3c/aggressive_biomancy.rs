// Generated from the card store by `just card header`: notes go below the end marker.
//! Aggressive Biomancy {X}{X}{G}{U}
//! Sorcery
//!
//! Create X tokens that are copies of target creature you control, except they have "When this
//! token enters, it fights up to one target creature you don't control."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AggressiveBiomancy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), yours()]),
        ))
        .effect(&create_copies_arriving(
            you(),
            target(),
            Amount::X,
            Some(ExceptIx::new(0)),
            &Arrival::NONE,
        ))])
    .grants(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Not(&yours())]),
        ))
        .effect(&fight(this(), target()))])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .card();
