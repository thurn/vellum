// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashroot Animist {2}{R}{G}
//! Creature — Lizard Druid, 4/4
//!
//! Trample
//! Whenever this creature attacks, another target creature you control gains trample and gets +X/+X
//! until end of turn, where X is this creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshrootAnimist
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .target(&TargetSpec::permanent(creature_you_control()).other())
        .effect(&modify(
            target(),
            &[
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Power(Objects::This),
                    PtSigns::Plus,
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
