// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunter's Mark {3}{G}
//! Instant
//!
//! This spell costs {3} less to cast if it targets a blue permanent you don't control.
//! This spell can't be countered.
//! Target creature you control gets +1/+1 until end of turn. Then it deals damage equal to its
//! power to target creature or planeswalker you don't control.
// End of the generated card header.
// Provisional (unread 05cc38f9b995, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntersMark
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Not(&Filter::Whose(&Players::You)),
                        Filter::Colors(Colors::BLUE),
                    ]),
                }),
                only: false,
            },
            SpellCost::Less(3),
        ))
        .on_the_stack(),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Whose(&Players::You)),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::PLANESWALKER),
                            Filter::Not(&Filter::Whose(&Players::You)),
                        ]),
                    ]),
                ),
            ])
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                damage_from(
                    nth_target(0),
                    &Recipients::Permanents(nth_target(1)),
                    Amount::Power(nth_target(0)),
                ),
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::StopThen])])
    .card();
