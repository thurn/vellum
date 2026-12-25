// Generated from the card store by `just card header`: notes go below the end marker.
//! Necklace of Girion {2}{G}
//! Legendary Artifact
//!
//! Whenever you cast a green spell and whenever a Forest you control enters, put a +1/+1 counter on
//! target creature you control.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 732070463e87, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Forest),
        Filter::Whose(&Players::You),
    ])),
);
const EVENT_TRIGGER_1: Trigger =
    Trigger::casts(Players::You, Filter::Colors(Colors::GREEN)).also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::NecklaceOfGirion
    .abilities(&[
        Ability::triggered(&EVENT_TRIGGER_1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();
