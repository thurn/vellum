// Generated from the card store by `just card header`: notes go below the end marker.
//! The Masters of Evil {5}{B}
//! Legendary Creature — Human Villain, 5/6
//!
//! Other Villains you control get +2/+1.
//! {1}{B}, Discard this card: Search your library for a Plan card, reveal it, put it into your
//! hand, then shuffle.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMastersOfEvil
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Villain),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::DISCARD]))
            .in_hand()
            .effect(&search(
                you(),
                Filter::Subtype(Subtype::Plan),
                Found::RevealToHand,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
