// Generated from the card store by `just card header`: notes go below the end marker.
//! Chameleon Spirit {3}{U}
//! Creature — Illusion Spirit, */*
//!
//! As this creature enters, choose a color.
//! Chameleon Spirit's power and toughness are each equal to the number of permanents of the chosen
//! color your opponents control.
// End of the generated card header.
// Provisional (unread c8f54825794e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChameleonSpirit
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Chosen(ChosenKind::Color),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Chosen(ChosenKind::Color),
                ]))),
            )],
        }),
    ])
    .card();
