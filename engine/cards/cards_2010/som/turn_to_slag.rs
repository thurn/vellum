// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn to Slag {3}{R}{R}
//! Sorcery
//!
//! Turn to Slag deals 5 damage to target creature. Destroy all Equipment attached to that creature.
// End of the generated card header.
// Provisional (unread 3dd367d6c0e9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::TurnToSlag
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
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
