// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoarding Broodlord {5}{B}{B}{B}
//! Creature — Dragon, 7/6
//!
//! Convoke
//! Flying
//! When this creature enters, search your library for a card, exile it face down, then shuffle. For
//! as long as that card remains exiled, you may play it.
//! Spells you cast from exile have convoke.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spells you cast from exile have convoke."
static CONVOKE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantPayment {
        spells: Filter::InZone(Zone::Exile),
        keyword: Keywords::CONVOKE,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::HoardingBroodlord
    .keywords(Keywords::CONVOKE.union(Keywords::FLYING))
    .abilities(&[
        when_enters(&sequence(&[
            search(you(), Filter::Any, Found::ExileFaceDown),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::rule_change(&CONVOKE),
    ])
    .card();
