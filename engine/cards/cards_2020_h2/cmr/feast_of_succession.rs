// Generated from the card store by `just card header`: notes go below the end marker.
//! Feast of Succession {4}{B}{B}
//! Sorcery
//!
//! All creatures get -4/-4 until end of turn. You become the monarch.
// End of the generated card header.
// Provisional (unread 277dc170c7d7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeastOfSuccession
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-4, -4)],
            Duration::EndOfTurn,
        ),
        become_monarch(you()),
    ]))])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
