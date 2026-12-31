// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Healer {2}{W}
//! Creature — Elf Cleric, 1/2
//!
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn. If it's a green
//! creature, prevent the next 2 damage instead.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ElvishHealer
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Is(
                Objects::Target(SpecIx::new(0)),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
            ),
            &prevent_next_damage(Recipients::target(SpecIx::new(0)), 2),
            &prevent_next_damage(Recipients::target(SpecIx::new(0)), 1),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
