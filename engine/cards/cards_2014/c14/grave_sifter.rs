// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Sifter {5}{G}
//! Creature — Elemental Beast, 5/7
//!
//! When this creature enters, each player chooses a creature type and returns any number of cards
//! of that type from their graveyard to their hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraveSifter
    .abilities(&[when_enters(&sequence(&[
        Effect::Choice(ChoiceEffect::EachChoosesCreatureTypeThenCards),
        return_to_hand(those()),
    ]))])
    .card();
