// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegis of the Legion {R}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has mentor. (Whenever it attacks, put a +1/+1 counter on target
//! attacking creature with lesser power.)
//! Whenever equipped creature mentors a creature, put a shield counter on that creature. (If that
//! creature would be dealt damage or destroyed, remove a shield counter from it instead.)
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever equipped creature mentors a creature".
const MENTORS: Trigger = Trigger::of(TriggerEvent::Mentors, vellum_card::Subject::AttachedTo);

pub static CARD: CardDef = Printed::AegisOfTheLegion
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::triggered(&MENTORS).effect(&add_counters(
            Objects::TriggeredOn,
            CounterKind::Shield,
            1,
        )),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[Ability::mentor()])
    .card();
