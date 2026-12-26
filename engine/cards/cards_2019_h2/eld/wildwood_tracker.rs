// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildwood Tracker {G}
//! Creature — Elf Warrior, 1/1
//!
//! Whenever this creature attacks or blocks, if you control another non-Human creature, this
//! creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OTHER_NON_HUMAN: Objects = Objects::Other(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        creature(),
        Filter::Not(&Filter::Subtype(Subtype::Human)),
        yours(),
    ]),
});
static PUMP: Effect = modify(
    this(),
    &[Modification::ModifyPt(1, 1)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::WildwoodTracker
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&exists(&OTHER_NON_HUMAN))
            .effect(&PUMP),
        Ability::triggered(&Trigger::BLOCKS)
            .only_if(&exists(&OTHER_NON_HUMAN))
            .effect(&PUMP)
            .in_paragraph_before(),
    ])
    .card();
