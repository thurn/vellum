// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Dance {2}{B}
//! Instant
//!
//! Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Return the top creature card of your graveyard to the battlefield. That creature gains haste
//! until end of turn. Exile it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseDance
    .casting(&[CastingOption::Buyback(mana("{2}"))])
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
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DANCE: &str = Card::CorpseDance;
    const CREATURE: &str = Prop::Vanilla;
    const OTHER: &str = Prop::Flier;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        // Buyback returns the card to hand, and the returned creature leaves at the end step.
        Scenario::new("Corpse Dance with buyback returns the topmost creature until the end step")
            .at(3, P0, TurnStep::PostcombatMain)
            .hand(P0, &[DANCE])
            .battlefield(P0, &[SWAMP; 5])
            .graveyard(P0, &[SWAMP, CREATURE, OTHER])
            .graveyard(P1, &[OTHER])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: DANCE,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.controls(CREATURE, 1),
                ME.has(Zone::Hand, DANCE, 1),
                ME.has(Zone::Graveyard, OTHER, 1),
                advance_to(3, TurnStep::End),
                Resolve,
                ME.has(Zone::Exile, CREATURE, 1),
            ]),
    ];
}
