// Generated from the card store by `just card header`: notes go below the end marker.
//! Gold Rush {1}{G}
//! Instant
//!
//! Create a Treasure token. Until end of turn, up to one target creature gets +2/+2 for each
//! Treasure you control.
// End of the generated card header.
// Provisional (unread fbc2c5f7a6f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GoldRush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            create_tokens(you(), &TREASURE, 1),
            modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Times(
                        2,
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Treasure),
                            Filter::Whose(&Players::You),
                        ]))),
                    ),
                    &Amount::Times(
                        2,
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Treasure),
                            Filter::Whose(&Players::You),
                        ]))),
                    ),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card()
    .creating(&[&TREASURE]);
