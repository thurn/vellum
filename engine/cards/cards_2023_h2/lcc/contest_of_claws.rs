// Generated from the card store by `just card header`: notes go below the end marker.
//! Contest of Claws {1}{G}
//! Sorcery
//!
//! Target creature you control deals damage equal to its power to another target creature. If
//! excess damage was dealt this way, discover X, where X is that excess damage. (Exile cards from
//! the top of your library until you exile a nonland card with that mana value or less. Cast it
//! without paying its mana cost or put it into your hand. Put the rest on the bottom in a random
//! order.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The excess damage dealt to the second target.
const EXCESS: Amount = Amount::ExcessDamage(nth_target(1));

pub static CARD: CardDef = Printed::ContestOfClaws
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::creature().distinct(),
        ])
        .effect(&sequence(&[
            damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            ),
            if_then(
                Condition::Compare(EXCESS, Comparison::AtLeast, Amount::Fixed(1)),
                &discover(EXCESS),
            ),
        ]))
        .where_x()])
    .card();
