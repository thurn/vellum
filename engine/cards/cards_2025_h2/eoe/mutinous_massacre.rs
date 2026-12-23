// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutinous Massacre {3}{B}{B}{R}{R}
//! Sorcery
//!
//! Choose odd or even. Destroy each creature with mana value of the chosen quality. Then gain
//! control of all creatures until end of turn. Untap them. They gain haste until end of turn. (Zero
//! is even.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OF_THE_CHOSEN_QUALITY: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Chosen(ChosenKind::Parity),
]);

const ALL_CREATURES: Objects = permanents(creature());

pub static CARD: CardDef = Printed::MutinousMassacre
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::Parity),
        destroy(permanents(OF_THE_CHOSEN_QUALITY)),
        modify(ALL_CREATURES, &[Modification::Control], Duration::EndOfTurn),
        Effect::Untap(ALL_CREATURES),
        modify(
            ALL_CREATURES,
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
