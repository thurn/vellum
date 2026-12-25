// Generated from the card store by `just card header`: notes go below the end marker.
//! Sharkey, Tyrant of the Shire {2}{U}{B}
//! Legendary Creature — Avatar Rogue, 2/4
//!
//! Activated abilities of lands your opponents control can't be activated unless they're mana
//! abilities.
//! Sharkey has all activated abilities of lands your opponents control except mana abilities.
//! Mana of any type can be spent to activate Sharkey's abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_LANDS: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::EachOpponent),
]);

static LENT: Lent = Lent {
    from: LentFrom::Battlefield(THEIR_LANDS),
    which: Lends::ActivatedNonMana,
};

pub static CARD: CardDef = Printed::SharkeyTyrantOfTheShire
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Matching(THEIR_LANDS),
                mana_abilities: false,
            },
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&LENT)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAnyTypeToActivate(this()),
            when: When::AsUsual,
        }),
    ])
    .card();
