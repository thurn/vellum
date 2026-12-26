// Generated from the card store by `just card header`: notes go below the end marker.
//! Organic Avulsion Unit {2}{B}
//! Artifact Creature — Borg, 2/3
//!
//! {2}: Artifact creatures you control gain menace until end of turn. (A creature with menace can't
//! be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread f5e742bd9fe9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrganicAvulsionUnit
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
