// Generated from the card store by `just card header`: notes go below the end marker.
//! Exotic Disease {4}{B}
//! Sorcery
//!
//! Domain — Target player loses X life and you gain X life, where X is the number of basic land
//! types among lands you control.
// End of the generated card header.
// Provisional (unread 3781c6904270, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExoticDisease
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            },
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();
