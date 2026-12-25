// Generated from the card store by `just card header`: notes go below the end marker.
//! Apocalypse Runner {2}{B}{R}
//! Artifact — Vehicle, 6/5
//!
//! {T}: Target creature you control with power 2 or less gains lifelink until end of turn and can't
//! be blocked this turn.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature you control with power 2 or less."
const SMALL_CREATURE: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    yours(),
    power_at_most(2),
]));

pub static CARD: CardDef = Printed::ApocalypseRunner
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&SMALL_CREATURE)
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::crew(3),
    ])
    .card();
