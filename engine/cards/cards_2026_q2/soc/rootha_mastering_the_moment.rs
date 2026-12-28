// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootha, Mastering the Moment {2}{U}{R}
//! Legendary Creature — Orc Sorcerer, 3/4
//!
//! At the beginning of combat on your turn, if you've cast an instant or sorcery spell this turn,
//! create an X/X blue and red Elemental creature token with flying and haste, where X is the
//! greatest mana value among instant and sorcery spells you've cast this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

static INSTANT_OR_SORCERY: Filter = instant_or_sorcery();

static ELEMENTAL: CardDef = Token::ElementalTokenUrXX
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::sized_by_x()])
    .card();

static SIZED_ELEMENTAL: SizedTokens = SizedTokens {
    player: you(),
    token: &ELEMENTAL,
    count: Amount::Fixed(1),
    size: Amount::Tally(
        Players::You,
        Tally::GreatestCastManaValue(&INSTANT_OR_SORCERY),
        Span::ThisTurn,
    ),
};

pub static CARD: CardDef = Printed::RoothaMasteringTheMoment
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &INSTANT_OR_SORCERY,
            ))
            .effect(&Effect::CreateSizedTokens(&SIZED_ELEMENTAL)),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
