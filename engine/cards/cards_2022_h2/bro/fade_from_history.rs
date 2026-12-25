// Generated from the card store by `just card header`: notes go below the end marker.
//! Fade from History {2}{G}{G}
//! Sorcery
//!
//! Each player who controls an artifact or enchantment creates a 2/2 green Bear creature token.
//! Then destroy all artifacts and enchantments.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAR: CardDef = Token::BearToken.card();

const ARTIFACT_OR_ENCHANTMENT: Filter = Filter::AnyOf(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::ENCHANTMENT),
]);

const CONTROLS_ARTIFACT_OR_ENCHANTMENT: Condition = Condition::Compare(
    Amount::Count(&Objects::InZoneOf {
        zone: Zone::Battlefield,
        players: &Players::ThatPlayer,
        filter: ARTIFACT_OR_ENCHANTMENT,
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::FadeFromHistory
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &if_then(
                CONTROLS_ARTIFACT_OR_ENCHANTMENT,
                &create_tokens(Players::ThatPlayer, &BEAR, 1),
            ),
        ),
        destroy(permanents(ARTIFACT_OR_ENCHANTMENT)),
    ]))])
    .card()
    .creating(&[&BEAR]);
