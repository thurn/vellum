// Generated from the card store by `just card header`: notes go below the end marker.
//! Root Out {2}{G}
//! Sorcery
//!
//! Destroy target artifact or enchantment.
//! Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (unread 02e5c6d465fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::RootOut
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), investigate()]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
