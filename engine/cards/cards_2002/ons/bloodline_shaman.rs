// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodline Shaman {1}{G}
//! Creature — Elf Wizard Shaman, 1/1
//!
//! {T}: Choose a creature type. Reveal the top card of your library. If that card is a creature
//! card of the chosen type, put it into your hand. Otherwise, put it into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodlineShaman
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        reveal(top_of_library(&Players::You, 1)),
        if_else(
            Condition::Is(
                those(),
                Filter::All(&[creature(), Filter::Chosen(ChosenKind::CreatureType)]),
            ),
            &return_to_hand(those()),
            &put_into_graveyard(those()),
        ),
    ]))])
    .card();
