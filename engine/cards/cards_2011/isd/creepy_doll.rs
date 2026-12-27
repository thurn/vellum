// Generated from the card store by `just card header`: notes go below the end marker.
//! Creepy Doll {5}
//! Artifact Creature — Construct, 1/1
//!
//! Indestructible
//! Whenever this creature deals combat damage to a creature, flip a coin. If you win the flip,
//! destroy that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreepyDoll
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&sequence(&[
            flip_coin(you()),
            if_then(if_you_win_the_flip(), &destroy(that_card())),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
