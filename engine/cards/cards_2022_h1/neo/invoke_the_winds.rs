// Generated from the card store by `just card header`: notes go below the end marker.
//! Invoke the Winds {1}{U}{U}{U}{U}
//! Sorcery
//!
//! Gain control of target artifact or creature. Untap it.
// End of the generated card header.
// Provisional (unread 3646fac1a107, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvokeTheWinds
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::Indefinite),
            Effect::Untap(target()),
        ]))])
    .card();
