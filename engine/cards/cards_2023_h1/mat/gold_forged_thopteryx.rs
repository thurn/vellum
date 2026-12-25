// Generated from the card store by `just card header`: notes go below the end marker.
//! Gold-Forged Thopteryx {W}{U}
//! Artifact Creature — Dinosaur Thopter, 1/3
//!
//! Flying, lifelink
//! Each legendary permanent you control has ward {2}. (Whenever it becomes the target of a spell or
//! ability an opponent controls, counter it unless that player pays {2}.)
// End of the generated card header.
// Provisional (unread 5a99c43bcf35, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldForgedThopteryx
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
