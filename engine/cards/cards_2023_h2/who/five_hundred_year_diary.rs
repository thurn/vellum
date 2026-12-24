// Generated from the card store by `just card header`: notes go below the end marker.
//! Five Hundred Year Diary {3}{U}
//! Legendary Artifact — Book Clue
//!
//! Five Hundred Year Diary enters tapped.
//! {T}: Add {U} for each Clue you control.
//! {2}, Sacrifice Five Hundred Year Diary: Draw a card.
// End of the generated card header.
// Provisional (unread e831b9da92e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiveHundredYearDiary
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Blue,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Clue),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        ),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
