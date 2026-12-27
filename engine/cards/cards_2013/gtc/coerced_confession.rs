// Generated from the card store by `just card header`: notes go below the end marker.
//! Coerced Confession {4}{U/B}
//! Sorcery
//!
//! Target player mills four cards. You draw a card for each creature card put into their graveyard
//! this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoercedConfession
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            mill(target_player(), 4),
            Effect::Draw {
                player: you(),
                count: Amount::Count(&Objects::Matching(
                    &Objects::Those,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InZone(Zone::Graveyard),
                    ]),
                )),
            },
        ]))])
    .wordings(&[Wording::of(0).says_you()])
    .card();
