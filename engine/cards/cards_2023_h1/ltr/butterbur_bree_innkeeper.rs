// Generated from the card store by `just card header`: notes go below the end marker.
//! Butterbur, Bree Innkeeper {2}{G}{W}
//! Legendary Creature — Human Peasant, 3/3
//!
//! At the beginning of your end step, if you don't control a Food, create a Food token. (It's an
//! artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

const YOUR_FOODS: Objects = permanents(Filter::All(&[Filter::Subtype(Subtype::Food), yours()]));

static NO_FOOD: Condition = Condition::Not(&Condition::Compare(
    Amount::Count(&YOUR_FOODS),
    Comparison::AtLeast,
    Amount::Fixed(1),
));

pub static CARD: CardDef = Printed::ButterburBreeInnkeeper
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&NO_FOOD)
            .effect(&create_tokens(you(), &FOOD, 1)),
    ])
    .card()
    .creating(&[&FOOD]);
