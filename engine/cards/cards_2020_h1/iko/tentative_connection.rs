// Generated from the card store by `just card header`: notes go below the end marker.
//! Tentative Connection {3}{R}
//! Sorcery
//!
//! This spell costs {3} less to cast if you control a creature with menace.
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn.
// End of the generated card header.
// Provisional (unread 0a6309b89d61, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TentativeConnection
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(3),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Keywords(Keywords::MENACE),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
