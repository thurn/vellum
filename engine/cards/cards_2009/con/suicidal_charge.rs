// Generated from the card store by `just card header`: notes go below the end marker.
//! Suicidal Charge {3}{B}{R}
//! Enchantment
//!
//! Sacrifice this enchantment: Creatures your opponents control get -1/-1 until end of turn. Those
//! creatures attack this turn if able.
// End of the generated card header.
// Provisional (unread b411d3955ad6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuicidalCharge
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustAttack(those()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
