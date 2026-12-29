// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismatic Undercurrents {3}{G}
//! Enchantment
//!
//! Vivid — When this enchantment enters, search your library for up to X basic land cards, where X
//! is the number of colors among permanents you control. Reveal those cards, put them into your
//! hand, then shuffle.
//! You may play an additional land on each of your turns.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismaticUndercurrents
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .effect(&Effect::Search {
                player: Players::You,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                count: Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
                found: Found::RevealToHand,
            }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
