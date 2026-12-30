// Generated from the card store by `just card header`: notes go below the end marker.
//! Caller of the Hunt {2}{G}
//! Creature — Human, */*
//!
//! As an additional cost to cast this spell, choose a creature type.
//! Caller of the Hunt's power and toughness are each equal to the number of creatures of the chosen
//! type on the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallerOfTheHunt
    .additional_cost(&[CostPart::choose_kind(ChosenKind::CreatureType)])
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ]))),
        )],
    })])
    .card();
