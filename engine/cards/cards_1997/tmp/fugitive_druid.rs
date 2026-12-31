// Generated from the card store by `just card header`: notes go below the end marker.
//! Fugitive Druid {3}{G}
//! Creature — Human Druid, 3/2
//!
//! Whenever this creature becomes the target of an Aura spell, you draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An Aura spell".
const AURA: Filter = Filter::Subtype(Subtype::Aura);

pub static CARD: CardDef = Printed::FugitiveDruid
    .abilities(&[Ability::triggered(&Trigger::becomes_target_of_spell(
        vellum_card::Subject::This,
        &AURA,
    ))
    .effect(&draw(you(), 1))])
    .wordings(&[Wording::of(0).says_you()])
    .card();
