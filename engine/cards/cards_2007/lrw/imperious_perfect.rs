// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperious Perfect {2}{G}
//! Creature — Elf Warrior, 2/2
//!
//! Other Elves you control get +1/+1.
//! {G}, {T}: Create a 1/1 green Elf Warrior creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Imperious Perfect
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::ImperiousPerfect
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elf),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &ELF_WARRIOR,
            1,
        )),
    ])
    .card()
    .creating(&[&ELF_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
