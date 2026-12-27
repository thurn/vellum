// Generated from the card store by `just card header`: notes go below the end marker.
//! Skill Borrower {2}{U}
//! Artifact Creature — Human Wizard, 1/3
//!
//! Play with the top card of your library revealed.
//! As long as the top card of your library is an artifact or creature card, this creature has all
//! activated abilities of that card. (If any of the abilities use that card's name, use this
//! creature's name instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All activated abilities of that card", the top card of your library if it is an artifact or
/// creature card.
static TOP_ARTIFACT_OR_CREATURE: Lent = Lent {
    from: LentFrom::LibraryTop(Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ])),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::SkillBorrower
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&TOP_ARTIFACT_OR_CREATURE)],
        }),
    ])
    .card();
