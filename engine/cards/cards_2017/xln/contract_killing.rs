// Generated from the card store by `just card header`: notes go below the end marker.
//! Contract Killing {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature. Create two Treasure tokens. (They're artifacts with "{T}, Sacrifice
//! this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread ba92cf7c4b2a, rulings, ui): `just set debt` says what is left to settle.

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
