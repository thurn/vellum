// Generated from the card store by `just card header`: notes go below the end marker.
//! Reflections of Littjara {4}{U}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Whenever you cast a spell of the chosen type, copy that spell. (A copy of a permanent spell
//! becomes a token.)
// End of the generated card header.
// Provisional (unread b2465d18f52d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReflectionsOfLittjara
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::triggered(
            &const { Trigger::casts(Players::You, Filter::Chosen(ChosenKind::CreatureType)) },
        )
        .effect(&copy_spell_keeping_targets(Objects::TriggeredOn)),
    ])
    .card();
