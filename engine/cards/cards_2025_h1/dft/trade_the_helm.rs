// Generated from the card store by `just card header`: notes go below the end marker.
//! Trade the Helm {4}{U}
//! Sorcery
//!
//! Exchange control of target artifact or creature you control and target artifact or creature an
//! opponent controls.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft bac2c5789949: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TradeTheHelm
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ])),
                TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ])
            .effect(&exchange_control(nth_target(0), nth_target(1))),
        Ability::cycling(mana("{2}")),
    ])
    .card();
