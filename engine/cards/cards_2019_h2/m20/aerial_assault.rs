// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Assault {2}{W}
//! Sorcery
//!
//! Destroy target tapped creature. You gain 1 life for each creature you control with flying.
// End of the generated card header.
// Provisional (unread 8b6f6e1b41d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialAssault
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::FLYING),
                ]))),
            },
        ]))])
    .card();
