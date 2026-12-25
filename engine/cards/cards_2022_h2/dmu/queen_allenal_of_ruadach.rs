// Generated from the card store by `just card header`: notes go below the end marker.
//! Queen Allenal of Ruadach {G}{W}{W}
//! Legendary Creature — Elf Noble, */*
//!
//! Queen Allenal of Ruadach's power and toughness are each equal to the number of creatures you
//! control.
//! If one or more creature tokens would be created under your control, those tokens plus a 1/1
//! white Soldier creature token are created instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Queen Allenal of Ruadach
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::QueenAllenalOfRuadach
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        Ability::replacing(&Replacement::plus_token_to(
            Players::You,
            Types::CREATURE,
            &SOLDIER,
        )),
    ])
    .card()
    .creating(&[&SOLDIER]);
