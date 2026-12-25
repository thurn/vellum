// Generated from the card store by `just card header`: notes go below the end marker.
//! Hotshot Investigators {5}{U}
//! Creature — Vedalken Detective, 4/4
//!
//! When this creature enters, return up to one other target creature to its owner's hand. If you
//! controlled it, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this
//! token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};

pub static CARD: CardDef = Printed::HotshotInvestigators
    .abilities(&[when_enters(&sequence(&[
        return_to_hand(target()),
        if_then(
            Condition::WasControlledBy(those(), &Players::You),
            &investigate(),
        ),
    ]))
    .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()).other())])
    .card()
    .creating(&[&CLUE]);
