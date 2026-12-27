// Generated from the card store by `just card header`: notes go below the end marker.
//! Artisan of Forms {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, you may have this creature become
//! a copy of target creature, except it has this ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtisanOfForms
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &become_copy_except(this(), target(), ExceptIx::new(0)),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &become_copy_except(this(), target(), ExceptIx::new(0)),
            )),
    ])
    .card();
