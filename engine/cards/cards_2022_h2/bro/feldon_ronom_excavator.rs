// Generated from the card store by `just card header`: notes go below the end marker.
//! Feldon, Ronom Excavator {1}{R}
//! Legendary Creature — Human Artificer, 2/2
//!
//! Haste
//! Feldon can't block.
//! Whenever Feldon is dealt damage, exile that many cards from the top of your library. Choose one
//! of them. Until the end of your next turn, you may play that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeldonRonomExcavator
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&sequence(&[
            exile(top_of_library_amount(&you(), &Amount::Carried)),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();
