// Generated from the card store by `just card header`: notes go below the end marker.
//! Ben-Ben, Akki Hermit {2}{R}{R}
//! Legendary Creature — Goblin Shaman, 1/1
//!
//! {T}: Ben-Ben deals damage to target attacking creature equal to the number of untapped Mountains
//! you control.
// End of the generated card header.
// Provisional (unread fffeb8895585, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenBenAkkiHermit
    .abilities(&[Ability::activated(Cost::TAP)
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Tapped),
            ]))),
        })])
    .card();
