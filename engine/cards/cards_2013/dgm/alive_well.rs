// Generated from the card store by `just card header`: notes go below the end marker.
//! Alive {3}{G}
//! Sorcery
//!
//! Create a 3/3 green Centaur creature token.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Well {W}
//! Sorcery
//!
//! You gain 2 life for each creature you control.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (unread 5c78873029e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Alive // Well
static CENTAUR: CardDef = Token::CentaurToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::AliveWell,
    PrintedShape::Alive,
    &[
        Printed::Alive.abilities(&[Ability::spell().effect(&create_tokens(you(), &CENTAUR, 1))]),
        Printed::Well.abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            ),
        })]),
        Face::fused(
            Card::AliveWell,
            &Printed::Alive.abilities(&[Ability::spell().effect(&create_tokens(
                you(),
                &CENTAUR,
                1,
            ))]),
            &Printed::Well.abilities(&[Ability::spell().effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
            })]),
            &[Ability::spell().effect(&sequence(&[
                create_tokens(you(), &CENTAUR, 1),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Times(
                        2,
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                    ),
                },
            ]))],
        ),
    ],
)
.creating(&[&CENTAUR]);
