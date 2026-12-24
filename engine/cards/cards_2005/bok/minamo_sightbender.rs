// Generated from the card store by `just card header`: notes go below the end marker.
//! Minamo Sightbender {1}{U}
//! Creature — Human Wizard, 1/2
//!
//! {X}, {T}: Target creature with power X or less can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 5a681fb84557, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinamoSightbender
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(Stat::Power, Comparison::AtMost, StatValue::X),
                ]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ))],
    )
    .card();
