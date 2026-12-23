// Generated from the card store by `just card header`: notes go below the end marker.
//! Secret Tunnel
//! Land — Cave
//!
//! This land can't be blocked.
//! {T}: Add {C}.
//! {4}, {T}: Two target creatures you control that share a creature type can't be blocked this
//! turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecretTunnel
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::exactly(
                    2,
                    TargetKind::Permanent,
                    Filter::All(&[creature(), yours()]),
                )
                .sharing(Quality::CreatureType),
            )
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
