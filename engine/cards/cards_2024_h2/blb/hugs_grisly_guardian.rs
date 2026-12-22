// Generated from the card store by `just card header`: notes go below the end marker.
//! Hugs, Grisly Guardian {X}{R}{R}{G}{G}
//! Legendary Creature — Badger Warrior, 5/5
//!
//! Trample
//! When Hugs enters, exile the top X cards of your library. Until the end of your next turn, you
//! may play those cards.
//! You may play an additional land on each of your turns.
// End of the generated card header.
// Phase draft ecd139383bdd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HugsGrislyGuardian
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&sequence(&[
            exile(top_of_library_amount(&you(), &Amount::X)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
    ])
    .card();
