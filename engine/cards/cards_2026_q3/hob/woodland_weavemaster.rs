// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Weavemaster {1}{G}
//! Creature — Elf Druid, 1/2
//!
//! Vigilance
//! Whenever another Elf you control enters, this creature gets +1/+1 until end of turn.
//! {T}: Add X mana of any one color, where X is this creature's power. Spend this mana only to cast
//! Elf spells and activate abilities of Elf sources.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WoodlandWeavemaster
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Power(Objects::This))],
        )
        .spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Elf),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Subtype(Subtype::Elf)),
            rider: None,
        })
        .where_x(),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
