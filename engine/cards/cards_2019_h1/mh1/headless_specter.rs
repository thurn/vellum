// Generated from the card store by `just card header`: notes go below the end marker.
//! Headless Specter {1}{B}{B}
//! Creature — Specter, 2/2
//!
//! Flying
//! Hellbent — Whenever this creature deals combat damage to a player, if you have no cards in hand,
//! that player discards a card at random.
// End of the generated card header.
// Provisional (unread f02b484aadb2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeadlessSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&discard_at_random(that_player(), Amount::Fixed(1))),
    ])
    .flavor_words(&[FlavorWord::new(0, "Hellbent")])
    .card();
