// Generated from the card store by `just card header`: notes go below the end marker.
//! Gwenna, Eyes of Gaea {2}{G}
//! Legendary Creature — Elf Druid Scout, 2/3
//!
//! {T}: Add two mana in any combination of colors. Spend this mana only to cast creature spells or
//! activate abilities of creature sources.
//! Whenever you cast a creature spell with power 5 or greater, put a +1/+1 counter on Gwenna and
//! untap it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(5)]),
);

pub static CARD: CardDef = Printed::GwennaEyesOfGaea
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::each_of(
                (1 << ManaColor::White.index())
                    | (1 << ManaColor::Blue.index())
                    | (1 << ManaColor::Black.index())
                    | (1 << ManaColor::Red.index())
                    | (1 << ManaColor::Green.index()),
                2,
            )],
        )
        .spent_only(&ManaRestriction {
            cast: Filter::Types(Types::CREATURE),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Types(Types::CREATURE)),
            rider: None,
        }),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            Effect::Untap(this()),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
