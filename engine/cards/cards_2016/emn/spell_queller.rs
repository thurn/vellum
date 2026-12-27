// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Queller {1}{W}{U}
//! Creature — Spirit, 2/3
//!
//! Flash
//! Flying
//! When this creature enters, exile target spell with mana value 4 or less.
//! When this creature leaves the battlefield, the exiled card's owner may cast that card without
//! paying its mana cost.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellQueller
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Spell, mana_value_at_most(4)))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::LEAVES).effect(&may_cast_free(
            Players::OwnerOf(Objects::ExiledWithThis),
            Objects::ExiledWithThis,
        )),
    ])
    .card();
