// Generated from the card store by `just card header`: notes go below the end marker.
//! You Find the Villains' Lair {1}{U}{U}
//! Instant
//!
//! Choose one —
//! • Foil Their Scheme — Counter target spell.
//! • Learn Their Secrets — Draw two cards, then discard two cards.
// End of the generated card header.
// Provisional (unread d0e83de7afb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YouFindTheVillainsLair
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&counter(target()), &[TargetSpec::spell()])
            .costed(ManaCost::NONE, Some("Foil Their Scheme")),
        Mode::new(&sequence(&[draw(you(), 2), discard(you(), 2)]), &[])
            .costed(ManaCost::NONE, Some("Learn Their Secrets")),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
