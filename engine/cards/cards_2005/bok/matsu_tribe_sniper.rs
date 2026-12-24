// Generated from the card store by `just card header`: notes go below the end marker.
//! Matsu-Tribe Sniper {1}{G}
//! Creature — Snake Warrior Archer, 1/1
//!
//! {T}: This creature deals 1 damage to target creature with flying.
//! Whenever this creature deals damage to a creature, tap that creature and it doesn't untap during
//! its controller's next untap step.
// End of the generated card header.
// Provisional (unread d0a43fe22d86, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::MatsuTribeSniper
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::This,
            Dealing::Any,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&sequence(&[
            Effect::Tap(that_card()),
            skip_next_untap(that_card()),
        ])),
    ])
    .card();
