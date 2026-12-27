// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloomshrieker {1}{B}{G}
//! Enchantment Creature — Cat Beast, 2/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, return target permanent card from your graveyard to your hand.
//! If this creature would die, exile it instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gloomshrieker
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::replacing(&Replacement::this_dies_to(Zone::Exile)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Gloomshrieker is exiled instead of dying")
        .interaction(&[Card::WrathOfGod])
        .battlefield(
            P0,
            &[
                Card::Gloomshrieker,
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
            ME.has(Zone::Exile, Card::Gloomshrieker, 1),
            ME.has(Zone::Graveyard, Card::Gloomshrieker, 0),
        ])];
}
