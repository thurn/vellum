// Generated from the card store by `just card header`: notes go below the end marker.
//! Driven {1}{G}
//! Sorcery
//!
//! Until end of turn, creatures you control gain trample and "Whenever this creature deals combat
//! damage to a player, draw a card."
//!
//! Despair {1}{B}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Until end of turn, creatures you control gain menace and "Whenever this creature deals combat
//! damage to a player, that player discards a card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: Objects = permanents(Filter::All(&[creature(), yours()]));

pub static CARD: CardDef = card_with_shape(
    Card::DrivenDespair,
    PrintedShape::Driven,
    &[
        Printed::Driven
            .abilities(&[Ability::spell().effect(&modify(
                YOURS,
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ))])
            .grants(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&draw(you(), 1)),
            ]),
        Printed::Despair
            .abilities(&[Ability::spell().effect(&modify(
                YOURS,
                &[
                    Modification::AddKeywords(Keywords::MENACE),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ))])
            .grants(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&discard(that_player(), 1)),
            ])
            .casting(&[CastingOption::Aftermath]),
    ],
);
