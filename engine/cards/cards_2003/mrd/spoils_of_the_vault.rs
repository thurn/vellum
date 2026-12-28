// Generated from the card store by `just card header`: notes go below the end marker.
//! Spoils of the Vault {B}
//! Instant
//!
//! Choose a card name. Reveal cards from the top of your library until you reveal a card with that
//! name, then put that card into your hand. Exile all other cards revealed this way, and you lose 1
//! life for each of the exiled cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The exiled cards": every card revealed this way but the one with the chosen name.
const EXILED: Amount = Amount::Count(&matching(
    &Objects::Those,
    Filter::Not(&Filter::Chosen(ChosenKind::CardName)),
));

pub static CARD: CardDef = Printed::SpoilsOfTheVault
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CardName),
        reveal_until_then(
            you(),
            Filter::Chosen(ChosenKind::CardName),
            &Revealed::new(PutTo::Hand { reveal: false }, LibraryRest::Exile),
        ),
        Effect::LoseLife {
            player: you(),
            amount: EXILED,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPOILS: &str = Card::SpoilsOfTheVault;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Spoils of the Vault stops at the named card")
            .battlefield(P0, &[Card::Swamp])
            .hand(P0, &[SPOILS])
            .library(
                P0,
                &[Card::Island, Card::Island, Card::Plains, Card::Island],
            )
            .actions(&[
                ME.casts(SPOILS),
                Resolve,
                ME.names(Card::Plains),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has(Zone::Exile, Card::Island, 2),
                ME.has(Zone::Library, Card::Island, 1),
                ME.life(18),
            ])];
}
