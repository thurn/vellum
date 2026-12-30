// Generated from the card store by `just card header`: notes go below the end marker.
//! Nettling Nuisance {2}{B}
//! Creature — Faerie Rogue, 3/1
//!
//! Flying
//! Whenever one or more Faeries you control deal combat damage to a player, that player creates a
//! 4/2 red Pirate creature token with "This token can't block." The token is goaded for the rest of
//! the game. (It attacks each combat if able and attacks a player other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PIRATE: CardDef = unprinted_token(
    "Pirate Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Pirate]),
    Colors::RED,
    Some((4, 2)),
)
.abilities(&[Ability::rule_change(&RuleChange {
    players: Players::You,
    what: Governed::Block(Objects::This),
    when: When::Never,
})])
.card();

pub static CARD: CardDef = Printed::NettlingNuisance
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::combat_damage_batch(
        Filter::All(&[
            Filter::Subtype(Subtype::Faerie),
            Filter::Whose(&Players::You),
        ]),
        Players::EachPlayer,
    ))
    .effect(&sequence(&[
        create_tokens(that_player(), &PIRATE, 1),
        goad_those_for_the_game(),
    ]))])
    .card()
    .creating(&[&PIRATE]);
