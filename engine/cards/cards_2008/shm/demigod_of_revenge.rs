// Generated from the card store by `just card header`: notes go below the end marker.
//! Demigod of Revenge {B/R}{B/R}{B/R}{B/R}{B/R}
//! Creature — Spirit Avatar, 5/4
//!
//! When you cast this spell, return all cards named Demigod of Revenge from your graveyard to the
//! battlefield.
//! Flying, haste
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemigodOfRevenge
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .effect(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::Named("Demigod of Revenge"),
        )))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
