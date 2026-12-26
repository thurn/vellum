// Generated from the card store by `just card header`: notes go below the end marker.
//! Poison the Cup {1}{B}{B}
//! Instant
//!
//! Destroy target creature. If this spell was foretold, scry 2.
//! Foretell {1}{B} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoisonTheCup
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                if_then(Condition::Paid(CastingKind::Foretell), &scry(you(), 2)),
            ])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{B}"))])
    .card();
