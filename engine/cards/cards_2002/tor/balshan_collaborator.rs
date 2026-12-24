// Generated from the card store by `just card header`: notes go below the end marker.
//! Balshan Collaborator {3}{U}
//! Creature — Bird Soldier, 2/2
//!
//! Flying
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread d90eca039749, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalshanCollaborator
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
