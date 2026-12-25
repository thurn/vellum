// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystical Tether {2}{W}
//! Enchantment
//!
//! You may cast this spell as though it had flash if you pay {2} more to cast it.
//! When this enchantment enters, exile target artifact or creature an opponent controls until this
//! enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MysticalTether
        .casting(&[CastingOption::AdditionalForFlash {
            cost: mana("{2}"),
            parts: &[],
        }])
        .abilities(&[when_enters(&exile_until_this_leaves(target())).target(
            &TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                Filter::Whose(&Players::EachOpponent),
            ])),
        )])
        .card();
