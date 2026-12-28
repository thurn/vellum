// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistform Mutant {4}{U}{U}
//! Creature — Illusion Mutant, 3/4
//!
//! {1}{U}: Choose a creature type other than Wall. Target creature becomes that type until end of
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_WALL: &Filter = &Filter::Not(&Filter::Subtype(Subtype::Wall));

pub static CARD: CardDef = Printed::MistformMutant
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            choose_creature_type_among(you(), NOT_WALL),
            modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::CreatureType,
                    set: true,
                }],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
