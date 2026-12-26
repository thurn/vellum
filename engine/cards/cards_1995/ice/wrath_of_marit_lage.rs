// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrath of Marit Lage {3}{U}{U}
//! Enchantment
//!
//! When this enchantment enters, tap all red creatures.
//! Red creatures don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (unread adce6aaa9e19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WrathOfMaritLage
    .abilities(&[
        when_enters(&Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::RED),
        ])))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::RED),
            ]))),
            when: When::Never,
        }),
    ])
    .card();
