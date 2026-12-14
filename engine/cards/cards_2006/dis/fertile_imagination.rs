// Generated from the card store by `just card header`: notes go below the end marker.
//! Fertile Imagination {2}{G}{G}
//! Sorcery
//!
//! Choose a card type. Target opponent reveals their hand. Create two 1/1 green Saproling creature
//! tokens for each card of the chosen type revealed this way. (Artifact, battle, creature,
//! enchantment, instant, kindred, land, planeswalker, and sorcery are card types.)
// End of the generated card header.

use crate::prelude::*;

/// The 1/1 green Saproling creature token.
pub static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::FertileImagination
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CardType),
            reveal(hand_of(&target_player())),
            Effect::CreateTokens {
                player: you(),
                token: &SAPROLING,
                count: Amount::Times(
                    2,
                    &Amount::Count(&Objects::Matching(
                        &Objects::Those,
                        Filter::Chosen(ChosenKind::CardType),
                    )),
                ),
                arrival: Arrival::NONE,
            },
        ]))])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
