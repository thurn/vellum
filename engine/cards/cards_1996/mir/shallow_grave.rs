// Generated from the card store by `just card header`: notes go below the end marker.
//! Shallow Grave {1}{B}
//! Instant
//!
//! Return the top creature card of your graveyard to the battlefield. That creature gains haste
//! until end of turn. Exile it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShallowGrave
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            return_to_battlefield(Objects::GraveyardTop {
                players: &Players::You,
                filter: Filter::Types(Types::CREATURE),
            }),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRAVE: &str = Card::ShallowGrave;
    const CREATURE: &str = Prop::Vanilla;
    const OTHER: &str = Prop::Flier;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the creature card nearest the top returns until the end step")
                .at(3, P0, TurnStep::PostcombatMain)
                .hand(P0, &[GRAVE])
                .battlefield(P0, &[SWAMP; 2])
                .graveyard(P0, &[SWAMP, CREATURE, OTHER])
                .graveyard(P1, &[OTHER])
                .actions(&[
                    ME.casts(GRAVE),
                    Resolve,
                    ME.controls(CREATURE, 1),
                    ME.has(Zone::Graveyard, OTHER, 1),
                    THEM.has(Zone::Graveyard, OTHER, 1),
                    advance_to(3, TurnStep::End),
                    Resolve,
                    ME.has(Zone::Exile, CREATURE, 1),
                ]),
        ];
}
