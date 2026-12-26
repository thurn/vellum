// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace, Cunning Castaway {1}{U}{U}
//! Legendary Planeswalker — Jace, loyalty 3
//!
//! +1: Whenever one or more creatures you control deal combat damage to a player this turn, draw a
//! card, then discard a card.
//! −2: Create a 2/2 blue Illusion creature token with "When this token becomes the target of a
//! spell, sacrifice it."
//! −5: Create two tokens that are copies of Jace, except they're not legendary.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jace, Cunning Castaway
static ILLUSION: CardDef = Token::IllusionToken
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::BecomesTargetOfSpell,
                vellum_card::Subject::This,
            )
        },
    )
    .effect(&sacrifice(this()))])
    .card();

pub static CARD: CardDef = Printed::JaceCunningCastaway
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&grant_trigger(3)),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &ILLUSION, 1)),
        Ability::activated(Cost::loyalty(-5)).effect(&create_copies_arriving(
            you(),
            this(),
            Amount::Fixed(2),
            Some(ExceptIx::new(0)),
            &Arrival::NONE,
        )),
        Ability::triggered(
            &Trigger::combat_damage_batch(
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                Players::EachPlayer,
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(0, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .excepts(&[CopyException::NOT_LEGENDARY])
    .card()
    .creating(&[&ILLUSION]);
