// Generated from the card store by `just card header`: notes go below the end marker.
//! Exile {2}{W}
//! Instant
//!
//! Exile target nonwhite attacking creature. You gain life equal to its toughness.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Exile
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::WHITE)),
                Filter::Attacking,
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
