// Generated from the card store by `just card header`: notes go below the end marker.
//! Reap and Sow {3}{G}
//! Sorcery
//!
//! Choose one —
//! • Destroy target land.
//! • Search your library for a land card, put that card onto the battlefield, then shuffle.
//! Entwine {1}{G} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReapAndSow
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&destroy(target()), &[TargetSpec::permanent(land())]),
        Mode::new(&search(you(), land(), Found::OntoBattlefield), &[]),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{1}{G}"),
        parts: &[],
    }])
    .card();
