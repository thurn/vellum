// Generated from the card store by `just card header`: notes go below the end marker.
//! Become the Avalanche {4}{G}{G}
//! Sorcery
//!
//! Draw a card for each creature you control with power 4 or greater. Then creatures you control
//! get +X/+X until end of turn, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BecomeTheAvalanche
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                power_at_least(4),
            ]))),
        },
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::plus_pt_by(
                &Amount::Count(&hand_of(&Players::You)),
                &Amount::Count(&hand_of(&Players::You)),
            )],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
