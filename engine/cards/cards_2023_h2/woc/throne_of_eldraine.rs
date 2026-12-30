// Generated from the card store by `just card header`: notes go below the end marker.
//! Throne of Eldraine {5}
//! Legendary Artifact
//!
//! As Throne of Eldraine enters, choose a color.
//! {T}: Add four mana of the chosen color. Spend this mana only to cast monocolored spells of that
//! color.
//! {3}, {T}: Draw two cards. Spend only mana of the chosen color to activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThroneOfEldraine
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(
            Cost::TAP,
            &[Term {
                kinds: Kinds::Chosen,
                amount: Amount::Fixed(4),
                uniform: false,
            }],
        )
        .spent_only(&ManaRestriction::chosen_monocolor()),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .effect(&draw(you(), 2))
            .spend_only_mana_of_chosen_color(),
    ])
    .card();
