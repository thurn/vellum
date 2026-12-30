// Generated from the card store by `just card header`: notes go below the end marker.
//! Gigantoplasm {3}{U}
//! Creature — Shapeshifter, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it has
//! "{X}: This creature has base power and toughness X/X."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gigantoplasm
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::CREATURE),
        Some(ExceptIx::new(0)),
    ))])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(
        &[Ability::activated(Cost::mana(mana("{X}"))).effect(&modify(
            this(),
            &[Modification::SetBasePt(&Amount::X, &Amount::X)],
            Duration::Indefinite,
        ))],
    )
    .card();
