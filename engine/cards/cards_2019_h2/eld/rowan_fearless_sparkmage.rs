// Generated from the card store by `just card header`: notes go below the end marker.
//! Rowan, Fearless Sparkmage {3}{R}{R}
//! Legendary Planeswalker — Rowan, loyalty 5
//!
//! +1: Up to one target creature gets +3/+0 and gains first strike until end of turn.
//! −2: Rowan deals 1 damage to each of up to two target creatures. Those creatures can't block this
//! turn.
//! −9: Gain control of all creatures until end of turn. Untap them. They gain haste until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ALL_CREATURES: Objects = permanents(creature());

pub static CARD: CardDef = Printed::RowanFearlessSparkmage
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(-9)).effect(&sequence(&[
            modify(ALL_CREATURES, &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(ALL_CREATURES),
            modify(
                ALL_CREATURES,
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
