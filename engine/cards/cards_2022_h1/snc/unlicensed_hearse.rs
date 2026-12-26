// Generated from the card store by `just card header`: notes go below the end marker.
//! Unlicensed Hearse {2}
//! Artifact — Vehicle, */*
//!
//! {T}: Exile up to two target cards from a single graveyard.
//! Unlicensed Hearse's power and toughness are each equal to the number of cards exiled with it.
//! Crew 2
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnlicensedHearse
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any).same_owner())
            .effect(&exile_linked(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&Objects::ExiledWithThis),
                &Amount::Count(&Objects::ExiledWithThis),
            )],
        }),
        Ability::crew(2),
    ])
    .card();
