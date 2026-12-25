// Generated from the card store by `just card header`: notes go below the end marker.
//! Flayed Nim {3}{B}
//! Creature — Skeleton, 2/2
//!
//! Whenever this creature deals combat damage to a creature, that creature's controller loses that
//! much life.
//! {2}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread f971e5862583, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlayedNim
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&Effect::LoseLife {
            player: controller_of(that_card()),
            amount: Amount::Carried,
        }),
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&regenerate(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
