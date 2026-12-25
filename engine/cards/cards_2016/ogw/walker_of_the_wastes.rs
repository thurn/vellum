// Generated from the card store by `just card header`: notes go below the end marker.
//! Walker of the Wastes {4}{C}
//! Creature — Eldrazi, 4/4
//!
//! ({C} represents colorless mana.)
//! Trample
//! This creature gets +1/+1 for each land you control named Wastes.
// End of the generated card header.
// Provisional (unread ecb614cdeac3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalkerOfTheWastes
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::Named("Wastes"),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::Named("Wastes"),
            ]))),
            PtSigns::Plus,
        )],
    })])
    .card();
