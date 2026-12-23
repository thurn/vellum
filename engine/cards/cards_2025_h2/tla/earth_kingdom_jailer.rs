// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Kingdom Jailer {2}{W}
//! Creature — Human Soldier Ally, 3/3
//!
//! When this creature enters, exile up to one target artifact, creature, or enchantment an opponent
//! controls with mana value 3 or greater until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthKingdomJailer
    .abilities(&[
        when_enters(&exile_until_this_leaves(target())).target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(
                    Types::ARTIFACT
                        .union(Types::CREATURE)
                        .union(Types::ENCHANTMENT),
                ),
                Filter::Whose(&Players::EachOpponent),
                Filter::Stat {
                    stat: Stat::ManaValue,
                    cmp: Comparison::AtLeast,
                    value: StatValue::Number(3),
                },
            ]),
        )),
    ])
    .card();
