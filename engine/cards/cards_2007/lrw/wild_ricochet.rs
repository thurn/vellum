// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Ricochet {2}{R}{R}
//! Instant
//!
//! You may choose new targets for target instant or sorcery spell. Then copy that spell. You may
//! choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildRicochet
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&sequence(&[
            Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChooseNew,
            }),
            copy_spell(target()),
        ]))])
    .card();
