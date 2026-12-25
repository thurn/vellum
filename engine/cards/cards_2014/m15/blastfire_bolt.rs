// Generated from the card store by `just card header`: notes go below the end marker.
//! Blastfire Bolt {5}{R}
//! Instant
//!
//! Blastfire Bolt deals 5 damage to target creature. Destroy all Equipment attached to that
//! creature.
// End of the generated card header.
// Provisional (unread 7d6d9338b69c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BlastfireBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            destroy(permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::AttachedTo(&Objects::Target(SpecIx::new(0))),
            ]))),
        ]))])
    .card();
