// Generated from the card store by `just card header`: notes go below the end marker.
//! Glaring Spotlight {1}
//! Artifact
//!
//! Creatures your opponents control with hexproof can be the targets of spells and abilities you
//! control as though they didn't have hexproof.
//! {3}, Sacrifice this artifact: Creatures you control gain hexproof until end of turn and can't be
//! blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures you control".
const YOUR_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::GlaringSpotlight
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::IgnoreHexproof(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::Keywords(Keywords::HEXPROOF),
            ]))),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            modify(
                YOUR_CREATURES,
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(YOUR_CREATURES),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
