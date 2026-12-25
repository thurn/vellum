// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of Secrets {5}{R}
//! Creature — Demon, 6/4
//!
//! First strike, haste
//! Symphony of Pain — Whenever you cast a spell from anywhere other than your hand, this creature
//! deals damage equal to that spell's mana value to target opponent.
// End of the generated card header.
// Provisional (unread 9cad84259d21, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeperOfSecrets
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_outside_hand(Players::You, Filter::Any) },
    )
    .target(&TargetSpec::opponent())
    .effect(&Effect::DealDamage {
        to: Recipients::Players(target_player()),
        amount: Amount::ManaValue(Objects::TriggeredOn),
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .flavor_words(&[FlavorWord::new(0, "Symphony of Pain")])
    .card();
