// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungry for More {B}{R}
//! Sorcery
//!
//! Create a 3/1 black and red Vampire creature token with trample, lifelink, and haste. Sacrifice
//! it at the beginning of the next end step.
//! Flashback {1}{B}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hungry for More
static VAMPIRE: CardDef = Token::VampireTokenBr
    .keywords(
        Keywords::TRAMPLE
            .union(Keywords::LIFELINK)
            .union(Keywords::HASTE),
    )
    .card();

pub static CARD: CardDef = Printed::HungryForMore
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &VAMPIRE, 1),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{B}{R}"),
        parts: &[],
    }])
    .card()
    .creating(&[&VAMPIRE]);
