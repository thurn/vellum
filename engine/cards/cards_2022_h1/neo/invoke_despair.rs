// Generated from the card store by `just card header`: notes go below the end marker.
//! Invoke Despair {1}{B}{B}{B}{B}
//! Sorcery
//!
//! Target opponent sacrifices a creature of their choice. If they can't, they lose 2 life and you
//! draw a card. Then repeat this process for an enchantment and a planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PENALTY: Effect = sequence(&[lose_life(target_player(), 2), draw(you(), 1)]);

pub static CARD: CardDef = Printed::InvokeDespair
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), creature(), 1),
            if_then(Condition::Not(&Condition::Did), &PENALTY),
            sacrifice_chosen(target_player(), Filter::Types(Types::ENCHANTMENT), 1),
            if_then(Condition::Not(&Condition::Did), &PENALTY),
            sacrifice_chosen(target_player(), Filter::Types(Types::PLANESWALKER), 1),
            if_then(Condition::Not(&Condition::Did), &PENALTY),
        ]))])
    .card();
