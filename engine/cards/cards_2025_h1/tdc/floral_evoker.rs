// Generated from the card store by `just card header`: notes go below the end marker.
//! Floral Evoker {2}{G}
//! Creature — Snake Druid, 2/3
//!
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
//! {G}, Discard a creature card: Return target land card from your graveyard to the battlefield
//! tapped.
// End of the generated card header.
// Provisional (unread 31b02d70271d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FloralEvoker
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{G}"),
            &[CostPart::discard(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: None,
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
