// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildwood Escort {4}{G}
//! Creature — Elf Warrior, 3/3
//!
//! When this creature enters, return target creature or battle card from your graveyard to your
//! hand.
//! If this creature would die, exile it instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildwoodEscort
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::BATTLE), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::replacing(&Replacement::THIS_DIES_EXILED),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Wildwood Escort is exiled instead of dying")
            .interaction(&[Card::WrathOfGod])
            .battlefield(
                P0,
                &[
                    Card::WildwoodEscort,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::WrathOfGod])
            .actions(&[
                ME.casts(Card::WrathOfGod),
                Resolve,
                ME.has(Zone::Exile, Card::WildwoodEscort, 1),
                ME.has(Zone::Graveyard, Card::WildwoodEscort, 0),
            ])];
}
