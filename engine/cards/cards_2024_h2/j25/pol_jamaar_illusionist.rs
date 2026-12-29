// Generated from the card store by `just card header`: notes go below the end marker.
//! Pol Jamaar, Illusionist {4}{U}{U}
//! Legendary Creature — Human Illusion Wizard, 4/5
//!
//! Flying
//! When Pol Jamaar enters, choose a creature type. Draw a card for each creature you control of
//! that type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PolJamaarIllusionist
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ]))),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
