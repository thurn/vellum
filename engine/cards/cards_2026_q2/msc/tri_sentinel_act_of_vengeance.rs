// Generated from the card store by `just card header`: notes go below the end marker.
//! Tri-Sentinel, Act of Vengeance {7}
//! Legendary Artifact Creature — Robot Villain, 7/7
//!
//! Flying, menace, trample
//! When Tri-Sentinel enters, for each opponent, Tri-Sentinel deals 3 damage to up to one target
//! creature that player controls.
//! Unearth {7} ({7}: Return this card from your graveyard to the battlefield. It gains haste. Exile
//! it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a
//! sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriSentinelActOfVengeance
    .keywords(
        Keywords::FLYING
            .union(Keywords::MENACE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .for_each_opponent(),
            )
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
        Ability::unearth(mana("{7}"), 2),
        Ability::unearth_exile(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
