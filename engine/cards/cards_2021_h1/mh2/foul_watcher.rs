// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul Watcher {1}{U}
//! Creature — Nightmare Bird, 1/2
//!
//! Flying
//! When this creature enters, surveil 1. (Look at the top card of your library. You may put that
//! card into your graveyard.)
//! Delirium — This creature gets +1/+0 as long as there are four or more card types among cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread 9dda303b1df2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoulWatcher
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&surveil(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
