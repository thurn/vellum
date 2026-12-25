// Generated from the card store by `just card header`: notes go below the end marker.
//! Nut Collector {5}{G}
//! Creature — Human Druid, 1/1
//!
//! At the beginning of your upkeep, you may create a 1/1 green Squirrel creature token.
//! Threshold — All Squirrels get +2/+2 as long as there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 1772feb3627a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nut Collector
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::NutCollector
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &create_tokens(you(), &SQUIRREL, 1))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Squirrel)),
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card()
    .creating(&[&SQUIRREL]);
