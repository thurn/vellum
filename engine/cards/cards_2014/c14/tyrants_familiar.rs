// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrant's Familiar {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying, haste
//! Lieutenant — As long as you control your commander, this creature gets +2/+2 and has "Whenever
//! this creature attacks, it deals 7 damage to target creature defending player controls."
// End of the generated card header.
// Provisional (unread dab9c6bdf9e7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyrantsFamiliar
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Commander,
                    Filter::Owned(&Players::You),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
    })
    .lieutenant()])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(7),
        })])
    .card();
