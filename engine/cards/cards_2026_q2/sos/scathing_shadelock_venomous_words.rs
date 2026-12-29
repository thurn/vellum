// Generated from the card store by `just card header`: notes go below the end marker.
//! Scathing Shadelock {4}{B}
//! Creature — Snake Warlock, 4/6
//!
//! At the beginning of your first main phase, this creature becomes prepared. (While it's prepared,
//! you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Venomous Words {B}
//! Sorcery
//!
//! Target creature you control gets +2/+0 and gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::ScathingShadelockVenomousWords,
    PrintedShape::ScathingShadelock,
    &[
        Printed::ScathingShadelock.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::PrecombatMain,
            Players::You,
        ))
        .effect(&PREPARE)]),
        Printed::VenomousWords.abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                ],
                Duration::EndOfTurn,
            ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Scathing Shadelock is prepared in your first main phase")
                .battlefield(P0, &[Card::ScathingShadelockVenomousWords])
                .library(P0, &[Card::Swamp; 2])
                .library(P1, &[Card::Island; 2])
                .actions(&[
                    ME.done_attacking(),
                    advance_to(2, TurnStep::Upkeep),
                    ME.has(Zone::Exile, "Venomous Words", 0),
                    ME.done_attacking(),
                    advance_to(3, TurnStep::PrecombatMain),
                    Resolve,
                    ME.has(Zone::Exile, "Venomous Words", 1),
                ]),
        ];
}
