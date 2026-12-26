// Generated from the card store by `just card header`: notes go below the end marker.
//! Automated Warfare System {2}{B}
//! Artifact Creature — Construct, 2/2
//!
//! Flying
//! Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, draw
//! a card.
// End of the generated card header.
// Provisional (unread 35254464eb2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AutomatedWarfareSystem
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&sequence(&[
        may(
            you(),
            &sacrifice_another(
                you(),
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ARTIFACT),
                ]),
            ),
        ),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
