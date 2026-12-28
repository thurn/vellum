// Generated from the card store by `just card header`: notes go below the end marker.
//! The Needs of the Many {1}{W}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Creatures you control gain hexproof and indestructible until end of turn. You gain hexproof
//! until end of turn. Prevent all damage that would be dealt to you this turn. Exile The Needs of
//! the Many.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::TheNeedsOfTheMany
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            YOUR_CREATURES,
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::HEXPROOF),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
        prevent_damage(
            Recipients::Players(you()),
            Prevention::All,
            None,
            PreventSide::To,
            false,
        ),
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The spell exiles itself after the creature is sacrificed")
                .hand(P0, &[Card::TheNeedsOfTheMany])
                .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Vanilla])
                .actions(&[
                    ME.casts(Card::TheNeedsOfTheMany),
                    Resolve,
                    ME.controls(Prop::Vanilla, 0),
                    ME.has(Zone::Exile, Card::TheNeedsOfTheMany, 1),
                ]),
        ];
}
