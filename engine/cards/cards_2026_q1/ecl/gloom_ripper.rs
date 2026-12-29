// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloom Ripper {3}{B}{B}
//! Creature — Elf Assassin, 4/4
//!
//! When this creature enters, target creature you control gets +X/+0 until end of turn and up to
//! one target creature an opponent controls gets -0/-X until end of turn, where X is the number of
//! Elves you control plus the number of Elf cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of Elves you control plus the number of Elf cards in your graveyard."
const ELVES_COUNT: Amount = Amount::Sum(
    &Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        yours(),
    ]))),
    &Amount::Count(&cards_in(
        Zone::Graveyard,
        &you(),
        Filter::Subtype(Subtype::Elf),
    )),
);

pub static CARD: CardDef = Printed::GloomRipper
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::plus_pt_by(&ELVES_COUNT, &Amount::Fixed(0))],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::minus_pt_by(&Amount::Fixed(0), &ELVES_COUNT)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
