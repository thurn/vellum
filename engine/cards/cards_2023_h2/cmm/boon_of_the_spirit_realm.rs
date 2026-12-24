// Generated from the card store by `just card header`: notes go below the end marker.
//! Boon of the Spirit Realm {3}{W}{W}
//! Enchantment
//!
//! Constellation — Whenever this enchantment or another enchantment you control enters, put a
//! blessing counter on this enchantment.
//! Creatures you control get +1/+1 for each blessing counter on this enchantment.
// End of the generated card header.
// Phase draft 944709a07615: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BoonOfTheSpiritRealm
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Blessing, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Blessing),
                &Amount::Counters(Objects::This, CounterKind::Blessing),
                PtSigns::Plus,
            )],
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
