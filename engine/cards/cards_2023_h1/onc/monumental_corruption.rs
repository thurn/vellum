// Generated from the card store by `just card header`: notes go below the end marker.
//! Monumental Corruption {3}{B}{B}
//! Sorcery
//!
//! Target player draws X cards and loses X life, where X is the number of artifacts you control.
// End of the generated card header.
// Provisional (unread 0470a19b03cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonumentalCorruption
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Draw {
                player: target_player(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            },
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
