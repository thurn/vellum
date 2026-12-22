// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruin Ghost {1}{W}
//! Creature — Spirit, 1/1
//!
//! {W}, {T}: Exile target land you control, then return it to the battlefield under your control.
// End of the generated card header.
// Phase draft 9278523f2b42: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::RuinGhost
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: Some(you()),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: None,
                }),
            ]))],
    )
    .card();
