// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuya Bearclaw {1}{R}{G}
//! Legendary Creature — Human Warrior, 2/2
//!
//! Whenever Tuya Bearclaw attacks, it gets +X/+X until end of turn, where X is the greatest power
//! among other creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GREATEST_OTHER_POWER: Amount = Amount::Greatest(
    Stat::Power,
    &Objects::Other(&permanents(creature_you_control())),
);

pub static CARD: CardDef = Printed::TuyaBearclaw
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &GREATEST_OTHER_POWER,
                &GREATEST_OTHER_POWER,
            )],
            Duration::EndOfTurn,
        ))])
    .card();
