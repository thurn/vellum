// Generated from the card store by `just card header`: notes go below the end marker.
//! The Locust God {4}{U}{R}
//! Legendary Creature — God, 4/4
//!
//! Flying
//! Whenever you draw a card, create a 1/1 blue and red Insect creature token with flying and haste.
//! {2}{U}{R}: Draw a card, then discard a card.
//! When The Locust God dies, return it to its owner's hand at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Locust God
static INSECT: CardDef = Token::InsectTokenUr
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .card();

pub static CARD: CardDef = Printed::TheLocustGod
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&create_tokens(
            you(),
            &INSECT,
            1,
        )),
        Ability::activated(Cost::mana(mana("{2}{U}{R}")))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::triggered(&Trigger::DIES)
            .effect(&delay_with(3, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::Then]),
        Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card()
    .creating(&[&INSECT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
