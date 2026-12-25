// Generated from the card store by `just card header`: notes go below the end marker.
//! Tinybones Joins Up {B}
//! Legendary Enchantment
//!
//! When Tinybones Joins Up enters, any number of target players each discard a card.
//! Whenever a legendary creature you control enters, any number of target players each mill a card
//! and lose 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SpecIx, Subject};

pub static CARD: CardDef = Printed::TinybonesJoinsUp
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player().range(0, u8::MAX))
            .effect(&for_each_player(
                Players::Target(SpecIx::new(0)),
                &discard(that_player(), 1),
            )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[
                Filter::Supertypes(Supertypes::LEGENDARY),
                creature(),
                yours(),
            ])),
        ))
        .target(&TargetSpec::player().range(0, u8::MAX))
        .effect(&for_each_player(
            Players::Target(SpecIx::new(0)),
            &sequence(&[mill(that_player(), 1), lose_life(that_player(), 1)]),
        )),
    ])
    .card();
