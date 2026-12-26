// Generated from the card store by `just card header`: notes go below the end marker.
//! Arena of the Ancients {3}
//! Artifact
//!
//! Legendary creatures don't untap during their controllers' untap steps.
//! When this artifact enters, tap all legendary creatures.
// End of the generated card header.
// Provisional (unread 1ce8a1fbba40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArenaOfTheAncients
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))),
            when: When::Never,
        }),
        when_enters(&Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ])))),
    ])
    .card();
