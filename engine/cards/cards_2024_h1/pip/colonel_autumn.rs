// Generated from the card store by `just card header`: notes go below the end marker.
//! Colonel Autumn {1}{W}{B}
//! Legendary Creature — Human Soldier, 2/3
//!
//! Lifelink
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! Other legendary creatures you control have exploit.
//! Whenever a creature you control exploits a creature, put a +1/+1 counter on each creature you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE_EXPLOITS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Exploits,
    vellum_card::Subject::A(creature_you_control()),
);

pub static CARD: CardDef = Printed::ColonelAutumn
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::exploit(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                creature_you_control(),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&YOUR_CREATURE_EXPLOITS).effect(&add_counters(
            permanents(creature_you_control()),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .grants(&[Ability::exploit()])
    .card();
