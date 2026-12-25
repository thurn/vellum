// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpsehatch {3}{B}{B}
//! Sorcery
//!
//! Destroy target nonblack creature. Create two 0/1 colorless Eldrazi Spawn creature tokens. They
//! have "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread 1f0a81ce4aff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::Corpsehatch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(you(), &ELDRAZI_SPAWN, 2),
        ]))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
