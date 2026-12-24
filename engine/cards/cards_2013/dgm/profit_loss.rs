// Generated from the card store by `just card header`: notes go below the end marker.
//! Profit {1}{W}
//! Instant
//!
//! Creatures you control get +1/+1 until end of turn.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Loss {2}{B}
//! Instant
//!
//! Creatures your opponents control get -1/-1 until end of turn.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (unread 568932701bfb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ProfitLoss,
    PrintedShape::Profit,
    &[
        Printed::Profit.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))]),
        Printed::Loss.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))]),
        Face::fused(
            Card::ProfitLoss,
            &Printed::Profit.abilities(&[Ability::spell().effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ))]),
            &Printed::Loss.abilities(&[Ability::spell().effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ))]),
            &[Ability::spell().effect(&sequence(&[
                modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ])),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                ),
            ]))],
        ),
    ],
);
