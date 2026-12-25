// Generated from the card store by `just card header`: notes go below the end marker.
//! Radha's Firebrand {1}{R}
//! Creature — Human Warrior, 3/1
//!
//! Whenever this creature attacks, target creature defending player controls with power less than
//! this creature's power can't block this turn.
//! Domain — {5}{R}: This creature gets +2/+2 until end of turn. This ability costs {1} less to
//! activate for each basic land type among lands you control. Activate only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadhasFirebrand
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
                    ]),
                )
                .that_player_controls(),
            )
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{5}{R}")))
            .costs_less_by(&Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ))
            .once_each_turn()
            .domain()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
