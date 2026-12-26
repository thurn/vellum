// Generated from the card store by `just card header`: notes go below the end marker.
//! Beledros Witherbloom {5}{B}{G}
//! Legendary Creature — Elder Dragon, 4/4
//!
//! Flying
//! At the beginning of each upkeep, create a 1/1 black and green Pest creature token with "When
//! this token dies, you gain 1 life."
//! Pay 10 life: Untap all lands you control. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 9fb1592ace94, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Beledros Witherbloom
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::BeledrosWitherbloom
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&create_tokens(you(), &PEST, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::Life(10)]))
            .once_each_turn()
            .effect(&Effect::Untap(permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])))),
    ])
    .card()
    .creating(&[&PEST]);
