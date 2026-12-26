// Generated from the card store by `just card header`: notes go below the end marker.
//! Mournwillow {1}{B}{G}
//! Creature — Plant Skeleton, 3/2
//!
//! Haste
//! Delirium — When this creature enters, if there are four or more card types among cards in your
//! graveyard, creatures with power 2 or less can't block this turn.
// End of the generated card header.
// Provisional (unread 90386d33f914, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mournwillow
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    power_at_most(2),
                ]))),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
