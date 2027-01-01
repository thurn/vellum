// Generated from the card store by `just card header`: notes go below the end marker.
//! Comeuppance {3}{W}
//! Instant
//!
//! Prevent all damage that would be dealt to you and planeswalkers you control this turn by sources
//! you don't control. If damage from a creature source is prevented this way, Comeuppance deals
//! that much damage to that creature. If damage from a noncreature source is prevented this way,
//! Comeuppance deals that much damage to the source's controller.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_PLANESWALKERS: Filter = Filter::All(&[Filter::Types(Types::PLANESWALKER), yours()]);

pub static CARD: CardDef = Printed::Comeuppance
    .abilities(&[
        Ability::spell().effect(&Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::Both(you(), permanents(YOUR_PLANESWALKERS)),
            prevention: Prevention::AllFromAnySource,
            from: Some(&Filter::Not(&Filter::Whose(&Players::You))),
            side: PreventSide::To,
            combat_only: false,
            then: Some(AbilityIx::new(1)),
        })),
        Ability::replacing(&Replacement::IF_PREVENTED)
            .effect(&Effect::Keyword(&KeywordEffect::ReflectPrevented)),
    ])
    .card();
