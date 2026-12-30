// Generated from the card store by `just card header`: notes go below the end marker.
//! Ignition Team {5}{R}{R}
//! Creature — Goblin Warrior, 0/0
//!
//! This creature enters with X +1/+1 counters on it, where X is the number of tapped lands on the
//! battlefield.
//! {2}{R}, Remove a +1/+1 counter from this creature: Target land becomes a 4/4 red Elemental
//! creature until end of turn. It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgnitionTeam
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::InZone(Zone::Battlefield),
                Filter::Tapped,
            ]))),
        ))
        .where_x(),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::SetColors(Colors::RED),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Elemental),
                ],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
