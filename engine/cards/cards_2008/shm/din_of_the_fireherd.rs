// Generated from the card store by `just card header`: notes go below the end marker.
//! Din of the Fireherd {5}{B/R}{B/R}{B/R}
//! Sorcery
//!
//! Create a 5/5 black and red Elemental creature token. Target opponent sacrifices a creature of
//! their choice for each black creature you control, then sacrifices a land of their choice for
//! each red creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEMENTAL: CardDef = Token::ElementalTokenBr.card();

pub static CARD: CardDef = Printed::DinOfTheFireherd
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            create_tokens(you(), &ELEMENTAL, 1),
            Effect::SacrificeChosen {
                player: target_player(),
                filter: creature(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Colors(Colors::BLACK),
                    creature(),
                    yours(),
                ]))),
                distinct_types: Types::NONE,
                other: false,
            },
            Effect::SacrificeChosen {
                player: target_player(),
                filter: land(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Colors(Colors::RED),
                    creature(),
                    yours(),
                ]))),
                distinct_types: Types::NONE,
                other: false,
            },
        ]))])
    .card()
    .creating(&[&ELEMENTAL]);
