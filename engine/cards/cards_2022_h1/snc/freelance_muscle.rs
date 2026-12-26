// Generated from the card store by `just card header`: notes go below the end marker.
//! Freelance Muscle {4}{G}
//! Creature — Rhino Warrior, 4/4
//!
//! Whenever this creature attacks or blocks, it gets +X/+X until end of turn, where X is the
//! greatest power and/or toughness among other creatures you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHERS: Objects = Objects::Other(&permanents(Filter::All(&[creature(), yours()])));
const POWER: Amount = Amount::Greatest(Stat::Power, &OTHERS);
const TOUGHNESS: Amount = Amount::Greatest(Stat::Toughness, &OTHERS);
const X: Amount = Amount::Sum(&POWER, &Amount::Difference(&TOUGHNESS, &POWER));

pub static CARD: CardDef = Printed::FreelanceMuscle
    .abilities(&[
        Ability::triggered(&const { Trigger::ATTACKS.also(&Trigger::BLOCKS) }).effect(&modify(
            this(),
            &[Modification::plus_pt_by(&X, &X)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
