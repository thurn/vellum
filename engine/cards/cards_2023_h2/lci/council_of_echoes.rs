// Generated from the card store by `just card header`: notes go below the end marker.
//! Council of Echoes {4}{U}{U}
//! Creature — Spirit Advisor, 4/4
//!
//! Flying
//! Descend 4 — When this creature enters, if there are four or more permanent cards in your
//! graveyard, return up to one target nonland permanent other than this creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CouncilOfEchoes
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            )),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            )
            .other(),
        )
        .effect(&return_to_hand(target()))])
    .flavor_words(&[FlavorWord::new(0, "Descend 4")])
    .card();
