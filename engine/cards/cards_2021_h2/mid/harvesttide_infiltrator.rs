// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvesttide Infiltrator {2}{R}
//! Creature — Human Werewolf, 3/2
//!
//! Trample
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Harvesttide Assailant
//! Creature — Werewolf, 4/4
//!
//! Trample
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HarvesttideInfiltrator,
    PrintedShape::HarvesttideInfiltrator,
    &[
        Printed::HarvesttideInfiltrator
            .keywords(Keywords::TRAMPLE)
            .abilities(&[Ability::daybound()]),
        Printed::HarvesttideAssailant
            .keywords(Keywords::TRAMPLE)
            .abilities(&[Ability::nightbound()]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INFILTRATOR: &str = Card::HarvesttideInfiltrator;
    const ASSAILANT: &str = "Harvesttide Assailant";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("It transforms at nightfall and transforms back at daybreak")
                .at(1, P0, TurnStep::End)
                .day()
                .battlefield(P0, &[INFILTRATOR])
                .hand(P1, &[Prop::ColorlessCreature, Prop::ColorlessCreature])
                .actions(&[
                    advance_to(2, TurnStep::Upkeep),
                    it_is(TimeOfDay::Night),
                    ME.controls(ASSAILANT, 1),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(Prop::ColorlessCreature),
                    Resolve,
                    THEM.casts(Prop::ColorlessCreature),
                    Resolve,
                    advance_to(3, TurnStep::Upkeep),
                    it_is(TimeOfDay::Day),
                    ME.controls(INFILTRATOR, 1),
                ]),
        ];
}
