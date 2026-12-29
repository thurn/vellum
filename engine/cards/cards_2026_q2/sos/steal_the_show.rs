// Generated from the card store by `just card header`: notes go below the end marker.
//! Steal the Show {2}{R}
//! Sorcery
//!
//! Choose one or both —
//! • Target player discards any number of cards, then draws that many cards.
//! • Steal the Show deals damage equal to the number of instant and sorcery cards in your graveyard
//! to target creature or planeswalker.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StealTheShow
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &sequence(&[
                    discard_up_to(target_player(), u8::MAX),
                    Effect::Draw {
                        player: target_player(),
                        count: Amount::ThatMany,
                    },
                ]),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    )),
                },
                &[TargetSpec::permanent(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]))],
            ),
        ],
    ))])
    .card();
