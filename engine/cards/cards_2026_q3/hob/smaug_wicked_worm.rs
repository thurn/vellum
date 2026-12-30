// Generated from the card store by `just card header`: notes go below the end marker.
//! Smaug, Wicked Worm {3}{B}{R}
//! Legendary Creature — Dragon, 5/5
//!
//! Flying
//! When Smaug enters, create X tapped Treasure tokens, where X is the number of artifacts your
//! opponents control.
//! Whenever you cast a spell, if mana from a Treasure was spent to cast it, you draw a card and
//! lose 1 life.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SmaugWickedWorm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                Arrival::TAPPED,
            )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .only_if(&Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpentFrom {
                    objects: Objects::TriggeredOn,
                    from: Subtype::Treasure,
                }),
                Comparison::MoreThan,
                Amount::Fixed(0),
            ))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .card()
    .creating(&[&TREASURE]);
