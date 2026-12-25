// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudsteel Kirin {2}{W}
//! Artifact Creature — Equipment Kirin, 3/2
//!
//! Flying
//! Equipped creature has flying and "You can't lose the game and your opponents can't win the
//! game."
//! Reconfigure {5} ({5}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudsteelKirin
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::FLYING),
                Modification::grant(0),
                Modification::grant(1),
            ],
        }),
        Ability::reconfigure_attach(mana("{5}")),
        Ability::reconfigure_unattach(mana("{5}")),
    ])
    .grants(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_WIN_GAME),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
