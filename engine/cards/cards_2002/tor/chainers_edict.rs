// Generated from the card store by `just card header`: notes go below the end marker.
//! Chainer's Edict {1}{B}
//! Sorcery
//!
//! Target player sacrifices a creature of their choice.
//! Flashback {5}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 80d859735dfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainersEdict
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sacrifice_chosen(
            target_player(),
            Filter::Types(Types::CREATURE),
            1,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{B}{B}"),
        parts: &[],
    }])
    .card();
