// Generated from the card store by `just card header`: notes go below the end marker.
//! Quick Fixer {2}{B}
//! Creature — Azra Employee, 2/3
//!
//! Menace
//! Whenever this creature deals combat damage to a player, open an Attraction. (Put the top card of
//! your Attraction deck onto the battlefield.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuickFixer
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&open_attractions(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_card::AttractionPrint;

    const BOOTH: &str = Card::InformationBooth;
    const PRINT: AttractionPrint = AttractionPrint(49);
    const FIXER: &str = Card::QuickFixer;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Quick Fixer opens an Attraction after dealing combat damage to a player",
            )
            .interaction(&[BOOTH])
            .attractions(P0, &[PRINT])
            .battlefield(P0, &[FIXER])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FIXER),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.life(18),
                ME.controls(BOOTH, 1),
            ]),
        ];
}
