// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Vessel {2}{B}
//! Creature — Human Cleric, 2/1
//!
//! When this creature dies, if it wasn't a Demon, return it to the battlefield under its owner's
//! control with two +1/+1 counters on it. It's a Demon in addition to its other types.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Return it ... under its owner's control with two +1/+1 counters on it. It's a Demon in
/// addition to its other types."
static RETURN: PutOnto = PutOnto {
    objects: Objects::TriggeredOnIn(Zone::Graveyard),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
    changed: &[Modification::AddSubtype(Subtype::Demon)],
    attacking_if: None,
    counters_if: None,
};
/// "If it wasn't a Demon", as it last existed on the battlefield.
static NOT_DEMON: Condition = Condition::Not(&Condition::Is(
    Objects::TriggeredOn,
    Filter::Subtype(Subtype::Demon),
));

pub static CARD: CardDef = Printed::InfernalVessel
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&NOT_DEMON)
        .effect(&put_onto_battlefield(&RETURN))])
    .card();
