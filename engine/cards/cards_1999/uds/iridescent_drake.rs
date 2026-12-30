// Generated from the card store by `just card header`: notes go below the end marker.
//! Iridescent Drake {3}{U}
//! Creature — Drake, 2/2
//!
//! Flying
//! When this creature enters, put target Aura card from a graveyard onto the battlefield under your
//! control attached to this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IridescentDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::graveyard_card(Filter::Subtype(Subtype::Aura)))
        .effect(&put_onto_attached(
            &onto_battlefield_under(target(), you()),
            &Filter::OneOf(&Objects::This),
        ))])
    .card();
