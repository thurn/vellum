// Generated from the card store by `just card header`: notes go below the end marker.
//! Caught Red-Handed {4}{R}
//! Instant
//!
//! This spell can't be countered. (This includes by the ward ability.)
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. Suspect it. (It has menace and can't block.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaughtRedHanded
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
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
                Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
                    target(),
                ))),
            ])),
    ])
    .card();
