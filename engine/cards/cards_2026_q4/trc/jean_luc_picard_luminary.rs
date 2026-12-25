// Generated from the card store by `just card header`: notes go below the end marker.
//! Jean-Luc Picard, Luminary {1}{U}{R}{W}
//! Legendary Creature — Human Officer, 2/4
//!
//! Whenever another historic permanent you control with mana value 3 or greater enters, draw a
//! card. (Artifacts, legendaries, and Sagas are historic.)
//! Seek out — Whenever you draw your second card each turn, put a +1/+1 counter on up to one other
//! target creature and two charge counters on up to one target Spacecraft.
// End of the generated card header.
// Provisional (unread 2c7f8785c068, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Whose(&Players::You),
        Filter::Historic,
        mana_value_at_least(3),
    ])),
);

pub static CARD: CardDef = Printed::JeanLucPicardLuminary
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .targeting(&[
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Subtype(Subtype::Spacecraft)),
            ])
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                add_counters(nth_target(1), CounterKind::Charge, 2),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::AndShared])])
    .flavor_words(&[FlavorWord::new(1, "Seek out")])
    .card();
