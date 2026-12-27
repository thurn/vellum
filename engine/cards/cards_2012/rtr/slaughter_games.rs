// Generated from the card store by `just card header`: notes go below the end marker.
//! Slaughter Games {2}{B}{R}
//! Sorcery
//!
//! This spell can't be countered.
//! Choose a nonland card name. Search target opponent's graveyard, hand, and library for any number
//! of cards with that name and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::SlaughterGames
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose_name_among(you(), &NONLAND),
                search_zones(
                    you(),
                    &target_player(),
                    &[Zone::Graveyard, Zone::Hand, Zone::Library],
                    Filter::Chosen(ChosenKind::CardName),
                    Found::Exile,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
