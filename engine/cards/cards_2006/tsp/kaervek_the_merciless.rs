// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaervek the Merciless {5}{B}{R}
//! Legendary Creature — Human Shaman, 5/4
//!
//! Whenever an opponent casts a spell, Kaervek deals damage equal to that spell's mana value to any
//! target.
// End of the generated card header.
// Provisional (unread 319281678d8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::KaervekTheMerciless
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ManaValue(Objects::TriggeredOn),
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .card();
