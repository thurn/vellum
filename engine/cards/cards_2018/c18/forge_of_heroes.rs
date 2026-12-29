// Generated from the card store by `just card header`: notes go below the end marker.
//! Forge of Heroes
//! Land
//!
//! {T}: Add {C}.
//! {T}: Choose target commander that entered this turn. Put a +1/+1 counter on it if it's a
//! creature and a loyalty counter on it if it's a planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgeOfHeroes
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Commander,
                Filter::EnteredThisTurn,
            ])))
            .effect(&sequence(&[
                if_then(
                    Condition::Is(target(), Filter::Types(Types::CREATURE)),
                    &add_counters(target(), CounterKind::PlusOne, 1),
                ),
                if_then(
                    Condition::Is(target(), Filter::Types(Types::PLANESWALKER)),
                    &add_counters(target(), CounterKind::Loyalty, 1),
                ),
            ])),
    ])
    .card();

