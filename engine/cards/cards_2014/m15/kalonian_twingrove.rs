// Generated from the card store by `just card header`: notes go below the end marker.
//! Kalonian Twingrove {5}{G}
//! Creature — Treefolk Warrior, */*
//!
//! Kalonian Twingrove's power and toughness are each equal to the number of Forests you control.
//! When this creature enters, create a green Treefolk Warrior creature token with "This token's
//! power and toughness are each equal to the number of Forests you control."
// End of the generated card header.
// Provisional (unread a64c28b511e6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kalonian Twingrove
static TREEFOLK_WARRIOR: CardDef = Token::TreefolkWarriorToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();

pub static CARD: CardDef = Printed::KalonianTwingrove
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        when_enters(&create_tokens(you(), &TREEFOLK_WARRIOR, 1)),
    ])
    .card()
    .creating(&[&TREEFOLK_WARRIOR]);
