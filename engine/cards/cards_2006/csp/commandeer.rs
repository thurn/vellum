// Generated from the card store by `just card header`: notes go below the end marker.
//! Commandeer {5}{U}{U}
//! Instant
//!
//! You may exile two blue cards from your hand rather than pay this spell's mana cost.
//! Gain control of target noncreature spell. You may choose new targets for it. (If that spell is
//! an artifact, enchantment, or planeswalker, the permanent enters under your control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Commandeer
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, noncreature()))
        .effect(&sequence(&[
            Effect::OnStack(StackEffect::GainControl { of: target() }),
            Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChooseNew,
            }),
        ]))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(2, Zone::Hand, Filter::Colors(Colors::BLUE))],
    }])
    .card();
