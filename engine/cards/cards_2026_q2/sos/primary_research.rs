// Generated from the card store by `just card header`: notes go below the end marker.
//! Primary Research {4}{W}
//! Enchantment
//!
//! When this enchantment enters, return target nonland permanent card with mana value 3 or less
//! from your graveyard to the battlefield.
//! At the beginning of your end step, if a card left your graveyard this turn, draw a card.
// End of the generated card header.
// Provisional (unread 134714c2a2b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimaryResearch
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsLeftGraveyard, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
