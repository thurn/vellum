// Generated from the card store by `just card header`: notes go below the end marker.
//! Suleiman's Legacy {R}{W}
//! Enchantment
//!
//! When this enchantment enters, destroy all Djinns and Efreets. They can't be regenerated.
//! Whenever a Djinn or Efreet enters, destroy it. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 387d8cb90d4c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::Subtype(Subtype::Djinn),
        Filter::Subtype(Subtype::Efreet),
    ])),
);

pub static CARD: CardDef = Printed::SuleimansLegacy
    .abilities(&[
        when_enters(&destroy_without_regeneration(permanents(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Djinn),
            Filter::Subtype(Subtype::Efreet),
        ])))),
        Ability::triggered(&TRIGGER_0).effect(&destroy_without_regeneration(that_card())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();
