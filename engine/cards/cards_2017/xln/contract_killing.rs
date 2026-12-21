// Generated from the card store by `just card header`: notes go below the end marker.
//! Contract Killing {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature. Create two Treasure tokens. (They're artifacts with "{T}, Sacrifice
//! this token: Add one mana of any color.")
// End of the generated card header.
// Phase draft ba92cf7c4b2a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ContractKilling
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(you(), &TREASURE, 2),
        ]))])
    .card()
    .creating(&[&TREASURE]);
