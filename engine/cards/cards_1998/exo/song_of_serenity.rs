// Generated from the card store by `just card header`: notes go below the end marker.
//! Song of Serenity {1}{G}
//! Enchantment
//!
//! Creatures that are enchanted can't attack or block.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures that are enchanted", whoever controls the Aura.
const ENCHANTED: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Enchanted { ours: false },
]));

pub static CARD: CardDef = Printed::SongOfSerenity
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(ENCHANTED),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(ENCHANTED),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an enchanted creature can't be declared as an attacker")
                .interaction(&[Card::HolyStrength])
                .battlefield(
                    P0,
                    &[
                        Card::SongOfSerenity,
                        Card::Plains,
                        Prop::GreenCreature,
                        Prop::Vanilla,
                    ],
                )
                .hand(P0, &[Card::HolyStrength])
                .actions(&[
                    ME.casts(Card::HolyStrength),
                    ME.targets(Prop::GreenCreature),
                    Resolve,
                    ME.passes(),
                    // The one creature that isn't enchanted, or done.
                    ME.deciding(DecisionKind::Attacker, 2),
                ]),
        ];
}
