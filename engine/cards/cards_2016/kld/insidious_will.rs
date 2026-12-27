// Generated from the card store by `just card header`: notes go below the end marker.
//! Insidious Will {2}{U}{U}
//! Instant
//!
//! Choose one —
//! • Counter target spell.
//! • You may choose new targets for target spell.
//! • Copy target instant or sorcery spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsidiousWill
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&counter(target()), &[TargetSpec::spell()]),
        Mode::new(
            &Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChooseNew,
            }),
            &[TargetSpec::spell()],
        ),
        Mode::new(
            &copy_spell(target()),
            &[TargetSpec::one(TargetKind::Spell, instant_or_sorcery())],
        ),
    ]))])
    .card();
