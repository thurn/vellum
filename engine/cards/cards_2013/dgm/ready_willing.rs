// Generated from the card store by `just card header`: notes go below the end marker.
//! Ready {1}{G}{W}
//! Instant
//!
//! Creatures you control gain indestructible until end of turn. Untap each creature you control.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Willing {1}{W}{B}
//! Instant
//!
//! Creatures you control gain deathtouch and lifelink until end of turn.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ReadyWilling,
    PrintedShape::Ready,
    &[
        Printed::Ready.abilities(&[Ability::spell().effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        ]))]),
        Printed::Willing.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        ))]),
        Face::fused(
            Card::ReadyWilling,
            &Printed::Ready.abilities(&[Ability::spell().effect(&sequence(&[
                modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                Effect::Untap(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            ]))]),
            &Printed::Willing.abilities(&[Ability::spell().effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(
                    Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                )],
                Duration::EndOfTurn,
            ))]),
            &[Ability::spell().effect(&sequence(&[
                modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                Effect::Untap(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::AddKeywords(
                        Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                    )],
                    Duration::EndOfTurn,
                ),
            ]))],
        ),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
