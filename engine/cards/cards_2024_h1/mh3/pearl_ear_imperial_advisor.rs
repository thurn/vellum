// Generated from the card store by `just card header`: notes go below the end marker.
//! Pearl-Ear, Imperial Advisor {1}{W}{W}
//! Legendary Creature — Fox Advisor, 3/4
//!
//! Lifelink
//! Enchantment spells you cast have affinity for Auras. (They cost {1} less to cast for each Aura
//! you control.)
//! Whenever you cast an Aura spell that targets a modified permanent you control, draw a card.
//! (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each Aura you control".
static YOUR_AURAS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    yours(),
])));

pub static CARD: CardDef = Printed::PearlEarImperialAdvisor
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::ENCHANTMENT),
            SpellCost::LessBy(&YOUR_AURAS),
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Targets {
                    what: &Recipients::Permanents(permanents(Filter::All(&[
                        yours(),
                        Filter::Modified,
                    ]))),
                    only: false,
                },
            ]),
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
