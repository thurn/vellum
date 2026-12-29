// Generated from the card store by `just card header`: notes go below the end marker.
//! Rendmaw, Creaking Nest {3}{B}{G}
//! Legendary Artifact Creature — Scarecrow, 5/5
//!
//! Reach, menace
//! When Rendmaw enters and whenever you play a card with two or more card types, each player
//! creates a tapped 2/2 black Bird creature token with flying. The tokens are goaded for the rest
//! of the game. (They attack each combat if able and attack a player other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

const fn both(one: &'static [Filter; 2]) -> Filter {
    Filter::All(one)
}

/// "A card with two or more card types": one of its types, and another of those listed after it.
const TWO_CARD_TYPES: Filter = Filter::AnyOf(&[
    both(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(
            Types::BATTLE
                .union(Types::CREATURE)
                .union(Types::ENCHANTMENT)
                .union(Types::KINDRED)
                .union(Types::LAND)
                .union(Types::PLANESWALKER)
                .union(Types::INSTANT)
                .union(Types::SORCERY),
        ),
    ]),
    both(&[
        Filter::Types(Types::BATTLE),
        Filter::Types(
            Types::CREATURE
                .union(Types::ENCHANTMENT)
                .union(Types::KINDRED)
                .union(Types::LAND)
                .union(Types::PLANESWALKER)
                .union(Types::INSTANT)
                .union(Types::SORCERY),
        ),
    ]),
    both(&[
        Filter::Types(Types::CREATURE),
        Filter::Types(
            Types::ENCHANTMENT
                .union(Types::KINDRED)
                .union(Types::LAND)
                .union(Types::PLANESWALKER)
                .union(Types::INSTANT)
                .union(Types::SORCERY),
        ),
    ]),
    both(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Types(
            Types::KINDRED
                .union(Types::LAND)
                .union(Types::PLANESWALKER)
                .union(Types::INSTANT)
                .union(Types::SORCERY),
        ),
    ]),
    both(&[
        Filter::Types(Types::KINDRED),
        Filter::Types(
            Types::LAND
                .union(Types::PLANESWALKER)
                .union(Types::INSTANT)
                .union(Types::SORCERY),
        ),
    ]),
    both(&[
        Filter::Types(Types::LAND),
        Filter::Types(
            Types::PLANESWALKER
                .union(Types::INSTANT)
                .union(Types::SORCERY),
        ),
    ]),
    both(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
    ]),
    both(&[
        Filter::Types(Types::INSTANT),
        Filter::Types(Types::SORCERY),
    ]),
]);

/// "Each player creates a tapped Bird token. The tokens are goaded for the rest of the game."
static FLOCK: Effect = sequence(&[
    create_tapped_tokens(Players::EachPlayer, &BIRD, 1),
    goad_those_for_the_game(),
]);

pub static CARD: CardDef = Printed::RendmawCreakingNest
    .keywords(Keywords::MENACE.union(Keywords::REACH))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&FLOCK),
        Ability::triggered(&Trigger::plays_card(
            Players::You,
            ZoneSet::ALL,
            TWO_CARD_TYPES,
        ))
        .effect(&FLOCK)
        .in_paragraph_before(),
    ])
    .card()
    .creating(&[&BIRD]);
