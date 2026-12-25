// Generated from the card store by `just card header`: notes go below the end marker.
//! Archmage of Echoes {4}{U}
//! Creature — Faerie Wizard, 4/4
//!
//! Flying, ward {2}
//! Whenever you cast a Faerie or Wizard permanent spell, copy it. (The copy becomes a token.)
// End of the generated card header.
// Provisional (unread 44082b9a9ac8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::PERMANENT),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Faerie),
            Filter::Subtype(Subtype::Wizard),
        ]),
    ]),
);

pub static CARD: CardDef = Printed::ArchmageOfEchoes
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&TRIGGER_0).effect(&copy_spell_keeping_targets(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
