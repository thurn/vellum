// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Leadfoot {4}{R}
//! Creature — Ogre, 3/3
//!
//! Whenever this creature becomes blocked by an artifact creature, destroy that creature.
// End of the generated card header.
// Provisional (unread 07d8458d2f8c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_blocked_by(
    &const {
        Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ])
    },
);

pub static CARD: CardDef = Printed::OgreLeadfoot
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&destroy(that_card()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
