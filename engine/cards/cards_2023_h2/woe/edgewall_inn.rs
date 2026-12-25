// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgewall Inn
//! Land
//!
//! This land enters tapped.
//! As this land enters, choose a color.
//! {T}: Add one mana of the chosen color.
//! {3}, {T}, Sacrifice this land: Return target card that has an Adventure from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EdgewallInn
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::HasAdventure,
                yours(),
            ])))
            .effect(&return_to_hand(target())),
    ])
    .card();
