// Generated from the card store by `just card header`: notes go below the end marker.
//! Portal to Phyrexia {9}
//! Artifact
//!
//! When this artifact enters, each opponent sacrifices three creatures of their choice.
//! At the beginning of your upkeep, put target creature card from a graveyard onto the battlefield
//! under your control. It's a Phyrexian in addition to its other types.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::PortalToPhyrexia
    .abilities(&[
        when_enters(&sacrifice_chosen(
            each_opponent(),
            Filter::Types(Types::CREATURE),
            3,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                changed: &[Modification::AddSubtype(Subtype::Phyrexian)],
                ..onto_battlefield_under(target(), Players::You)
            })),
    ])
    .card();
