// Generated from the card store by `just card header`: notes go below the end marker.
//! Declaration of Naught {U}{U}
//! Enchantment
//!
//! As this enchantment enters, choose a card name.
//! {U}: Counter target spell with the chosen name.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeclarationOfNaught
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName)),
        Ability::activated(Cost::mana(mana("{U}")))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Chosen(ChosenKind::CardName),
            ))
            .effect(&counter(target())),
    ])
    .card();
