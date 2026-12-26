// Generated from the card store by `just card header`: notes go below the end marker.
//! Arni Brokenbrow {2}{R}
//! Legendary Creature — Human Berserker, 3/3
//!
//! Haste
//! Boast — {1}: You may have Arni's base power become 1 plus the greatest power among other
//! creatures you control until end of turn. (Activate only if this creature attacked this turn and
//! only once each turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArniBrokenbrow
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .effect(&may(
            you(),
            &modify(
                this(),
                &[Modification::SetBasePower(&Amount::Plus(
                    1,
                    &Amount::Greatest(
                        Stat::Power,
                        &Objects::Other(&permanents(creature_you_control())),
                    ),
                ))],
                Duration::EndOfTurn,
            ),
        ))
        .boast()])
    .card();
