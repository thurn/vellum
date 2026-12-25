// Generated from the card store by `just card header`: notes go below the end marker.
//! Random Encounter {4}{R}{R}
//! Sorcery
//!
//! Shuffle your library, then mill four cards. Put each creature card milled this way onto the
//! battlefield. They gain haste. At the beginning of the next end step, return those creatures to
//! their owner's hand.
//! Flashback {6}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RandomEncounter
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{R}{R}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            shuffle(you()),
            mill(you(), 4),
            put_onto_battlefield(&PutOnto {
                objects: matching(&those(), creature()),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The delayed ability carries every creature that entered, not one of them.
        Scenario::new("Both creatures return to hand at the next end step")
            .battlefield(P0, &[Card::Mountain; 6])
            .hand(P0, &[Card::RandomEncounter])
            .library(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::FlashCreature,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(Card::RandomEncounter),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::FlashCreature, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Prop::FlashCreature, 1),
            ]),
    ];
}
