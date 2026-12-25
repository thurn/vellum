// Generated from the card store by `just card header`: notes go below the end marker.
//! Decoction Module {2}
//! Artifact
//!
//! Whenever a creature you control enters, you get {E} (an energy counter).
//! {4}, {T}: Return target creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 15610228cbd0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DecoctionModule
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
