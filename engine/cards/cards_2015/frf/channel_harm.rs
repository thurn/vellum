// Generated from the card store by `just card header`: notes go below the end marker.
//! Channel Harm {5}{W}
//! Instant
//!
//! Prevent all damage that would be dealt to you and permanents you control this turn by sources
//! you don't control. If damage is prevented this way, you may have Channel Harm deal that much
//! damage to target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChannelHarm
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::Damage(DamageInstruction::PreventDamage {
                to: Recipients::Both(you(), permanents(Filter::Whose(&Players::You))),
                prevention: Prevention::AllFromOthersToYouAndYours,
                from: Some(&Filter::Not(&Filter::Whose(&Players::You))),
                side: PreventSide::To,
                combat_only: false,
                then: Some(AbilityIx::new(1)),
            })),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::Permanents(Objects::Carried),
                amount: Amount::Carried,
            },
        )),
    ])
    .card();
