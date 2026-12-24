// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain America, Wings of Freedom {2}{W}
//! Legendary Creature — Human Soldier Hero, 3/1
//!
//! Flying, first strike, ward {1}
//! Whenever Captain America attacks, each other Hero you control gets +X/+X until end of turn,
//! where X is Captain America's toughness.
// End of the generated card header.
// Provisional (unread c5670e796e3c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainAmericaWingsOfFreedom
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Hero),
                    Filter::Whose(&Players::You),
                ]))),
                &[Modification::plus_pt_by(
                    &Amount::Toughness(Objects::This),
                    &Amount::Toughness(Objects::This),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
