// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Coffers {4}{B}
//! Creature — Human Wizard, 4/4
//!
//! {2}, {T}: Add {B} for each Swamp you control.
// End of the generated card header.
// Provisional (unread a933f6f7946d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheCoffers
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{2}"), &[CostPart::TAP]),
        &[Term::counted(
            ManaColor::Black,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
            ]))),
        )],
    )])
    .card();
