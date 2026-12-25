// Generated from the card store by `just card header`: notes go below the end marker.
//! Bouncer's Beatdown {2}{G}
//! Instant
//!
//! This spell costs {2} less to cast if it targets a black permanent.
//! Bouncer's Beatdown deals X damage to target creature or planeswalker, where X is the greatest
//! power among creatures you control. If that creature or planeswalker would die this turn, exile
//! it instead.
// End of the generated card header.
// Provisional (unread c444ae625232, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BouncersBeatdown
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Colors(Colors::BLACK),
                }),
                only: false,
            },
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Greatest(
                        Stat::Power,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                },
                exile_instead_if_dies_this_turn(target()),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[
            (1, Reference::That(ReferenceNoun::Creature)),
            (2, Reference::It),
        ]),
    ])
    .card();
