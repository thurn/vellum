// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulalek, Fused Atrocity {C/W}{C/U}{C/B}{C/R}{C/G}
//! Legendary Creature — Eldrazi, 2/5
//!
//! Devoid (This card has no color.)
//! Whenever you cast an Eldrazi spell, you may pay {C}{C}. If you do, copy all spells you control,
//! then copy all other activated and triggered abilities you control. You may choose new targets
//! for the copies. (Mana abilities can't be copied.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UlalekFusedAtrocity
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Subtype(Subtype::Eldrazi),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{C}{C}")),
        if_then(
            if_you_do(),
            &Effect::OnStack(StackEffect::CopyControlledExceptSelf),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
