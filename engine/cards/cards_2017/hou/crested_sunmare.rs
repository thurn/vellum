// Generated from the card store by `just card header`: notes go below the end marker.
//! Crested Sunmare {3}{W}{W}
//! Creature — Horse, 5/5
//!
//! Other Horses you control have indestructible.
//! At the beginning of each end step, if you gained life this turn, create a 5/5 white Horse
//! creature token.
// End of the generated card header.
// Provisional (unread f60144469617, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Crested Sunmare
static HORSE: CardDef = Token::HorseToken.card();

pub static CARD: CardDef = Printed::CrestedSunmare
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Horse),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &HORSE, 1)),
    ])
    .card()
    .creating(&[&HORSE]);
