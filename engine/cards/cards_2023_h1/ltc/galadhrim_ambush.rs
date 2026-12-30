// Generated from the card store by `just card header`: notes go below the end marker.
//! Galadhrim Ambush {3}{G}
//! Instant
//!
//! Create X 1/1 green Elf Warrior creature tokens, where X is the number of attacking creatures.
//! Prevent all combat damage that would be dealt this turn by non-Elf creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::GaladhrimAmbush
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        create_tokens_arriving(
            you(),
            &ELF_WARRIOR,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
            Arrival::NONE,
        ),
        prevent_all_combat_damage(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Elf)),
            ])),
            PreventSide::By,
        ),
    ]))])
    .card()
    .creating(&[&ELF_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
