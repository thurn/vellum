// Generated from the card store by `just card header`: notes go below the end marker.
//! Proft, Sinister Mastermind {2}{B}
//! Legendary Creature — Human Rogue, 5/5
//!
//! Threshold — You can't cast this spell unless there are seven or more cards in your graveyard.
//! Menace
//! {B}, Discard this card: Target creature gets -3/-1 until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Seven other cards: one cast from the graveyard doesn't count itself.
const SEVEN_IN_YOUR_GRAVEYARD: Condition = Condition::Compare(
    Amount::Count(&Objects::Other(&Objects::All {
        zone: Zone::Graveyard,
        filter: yours(),
    })),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::ProftSinisterMastermind
    .keywords(Keywords::MENACE)
    .cast_only_if(&SEVEN_IN_YOUR_GRAVEYARD)
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-3, -1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Proft is cast with seven cards in your graveyard")
                .hand(P0, &[Card::ProftSinisterMastermind])
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
                .graveyard(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .actions(&[
                    ME.casts(Card::ProftSinisterMastermind),
                    Resolve,
                    ME.has(Zone::Battlefield, Card::ProftSinisterMastermind, 1),
                ]),
        ];
}
