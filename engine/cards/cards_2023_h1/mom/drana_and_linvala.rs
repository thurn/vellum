// Generated from the card store by `just card header`: notes go below the end marker.
//! Drana and Linvala {1}{W}{W}{B}
//! Legendary Creature — Vampire Angel, 3/4
//!
//! Flying, vigilance
//! Activated abilities of creatures your opponents control can't be activated.
//! Drana and Linvala has all activated abilities of all creatures your opponents control. You may
//! spend mana as though it were mana of any color to activate those abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

static LENT: Lent = Lent {
    from: LentFrom::Battlefield(THEIR_CREATURES),
    which: Lends::ActivatedAnyColor,
};

pub static CARD: CardDef = Printed::DranaAndLinvala
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Matching(THEIR_CREATURES),
                mana_abilities: true,
            },
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&LENT)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
