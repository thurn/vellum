// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnhand Eulogist {3}{B}
//! Creature — Elf Warlock, 3/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, mill three cards. Then if there is an Elf card in your graveyard,
//! each opponent loses 2 life and you gain 2 life. (To mill three cards, put the top three cards of
//! your library into your graveyard.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ELVES_IN_GY: Objects = cards_in(Zone::Graveyard, &you(), Filter::Subtype(Subtype::Elf));

pub static CARD: CardDef = Printed::DawnhandEulogist
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 3),
        if_then(
            Condition::Compare(
                Amount::Count(&ELVES_IN_GY),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &sequence(&[lose_life(each_opponent(), 2), gain_life(you(), 2)]),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
