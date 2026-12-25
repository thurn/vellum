// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Beastmaster {2}{G}
//! Creature — Human Shaman, 1/1
//!
//! Whenever this creature attacks, each other creature you control gets +X/+X until end of turn,
//! where X is this creature's power.
// End of the generated card header.
// Provisional (unread ed028848e4d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildBeastmaster
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::This),
                &Amount::Power(Objects::This),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
