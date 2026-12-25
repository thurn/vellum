// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinkweed Imp {2}{B}
//! Creature — Imp, 1/2
//!
//! Flying
//! Whenever this creature deals combat damage to a creature, destroy that creature.
//! Dredge 5 (If you would draw a card, you may mill five cards instead. If you do, return this card
//! from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 5076586281da, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StinkweedImp
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
            .effect(&destroy(that_card())),
        Ability::replacing(&Replacement::dredge(5)),
    ])
    .card();
