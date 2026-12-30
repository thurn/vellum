// Generated from the card store by `just card header`: notes go below the end marker.
//! Nardole, Resourceful Cyborg {1}{U}
//! Legendary Artifact Creature — Scientist, 1/2
//!
//! {T}: Add {U} for each counter on Nardole. Spend this mana only to cast noncreature spells.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE_ONLY: ManaRestriction = ManaRestriction {
    cast: Filter::Not(&Filter::Types(Types::CREATURE)),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::NardoleResourcefulCyborg
    .abilities(&[
        Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP]),
            &[Term::counted(
                ManaColor::Blue,
                Amount::AllCounters(&Objects::This),
            )],
        )
        .spent_only(&NONCREATURE_ONLY),
        Ability::undying(),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .card();
