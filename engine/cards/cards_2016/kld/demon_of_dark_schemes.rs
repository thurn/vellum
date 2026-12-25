// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon of Dark Schemes {3}{B}{B}{B}
//! Creature — Demon, 5/5
//!
//! Flying
//! When this creature enters, all other creatures get -2/-2 until end of turn.
//! Whenever another creature dies, you get {E} (an energy counter).
//! {2}{B}, Pay {E}{E}{E}{E}: Put target creature card from a graveyard onto the battlefield tapped
//! under your control.
// End of the generated card header.
// Provisional (unread 1751dfbd1143, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::DemonOfDarkSchemes
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&modify(
            Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::PayCounters(CounterKind::Energy, 4)],
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: Some(you()),
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();
