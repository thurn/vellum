// Generated from the card store by `just card header`: notes go below the end marker.
//! Rocksteady, Mutant Marauder {2}{G}
//! Legendary Creature — Rhino Mutant, 3/3
//!
//! Partner with Bebop, Skull & Crossbones (When this creature enters, target player may put Bebop
//! into their hand from their library, then shuffle.)
//! Trample
//! Whenever another nontoken creature you control enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread a955d4d16858, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RocksteadyMutantMarauder
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Bebop, Skull & Crossbones")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Bebop, Skull & Crossbones"),
        )),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
