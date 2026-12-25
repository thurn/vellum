// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrosquito {3}{B}
//! Creature — Phyrexian Insect, 0/0
//!
//! Flying
//! This creature enters with two oil counters on it.
//! This creature gets +1/+1 for each oil counter on it.
//! Whenever another creature or artifact you control is put into a graveyard from the battlefield,
//! put an oil counter on this creature.
// End of the generated card header.
// Provisional (unread 1260ecdeb7ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    ])),
);

pub static CARD: CardDef = Printed::Necrosquito
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(2),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Oil),
                &Amount::Counters(Objects::This, CounterKind::Oil),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Oil, 1)),
    ])
    .card();
