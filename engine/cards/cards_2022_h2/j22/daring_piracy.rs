// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Piracy {2}{R}
//! Enchantment
//!
//! At the beginning of combat on your turn, create a 1/1 red Pirate creature token with menace and
//! haste. Exile it at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread d4a60270a27a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PIRATE: CardDef = unprinted_token(
    "Pirate Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Pirate]),
    Colors::RED,
    Some((1, 1)),
)
.keywords(Keywords::MENACE.union(Keywords::HASTE))
.card();

pub static CARD: CardDef = Printed::DaringPiracy
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[create_tokens(you(), &PIRATE, 1), delay_with(1, those())]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&PIRATE]);
