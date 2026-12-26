// Generated from the card store by `just card header`: notes go below the end marker.
//! Dregs of Sorrow {X}{4}{B}
//! Sorcery
//!
//! Destroy X target nonblack creatures. Draw X cards.
// End of the generated card header.
// Provisional (unread b0f51122babb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DregsOfSorrow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::Draw {
                player: you(),
                count: Amount::X,
            },
        ]))])
    .card();
