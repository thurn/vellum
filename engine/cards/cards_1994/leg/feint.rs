// Generated from the card store by `just card header`: notes go below the end marker.
//! Feint {R}
//! Instant
//!
//! Tap all creatures blocking target attacking creature. Prevent all combat damage that would be
//! dealt this turn by that creature and each creature blocking it.
// End of the generated card header.

use crate::prelude::*;

const BLOCKERS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::InCombatWith(CombatSide::Blocking, &target()),
]));

pub static CARD: CardDef = Printed::Feint
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])))
        .effect(&sequence(&[
            Effect::Tap(BLOCKERS),
            prevent_all_combat_damage(target(), PreventSide::By),
            for_each_object(
                BLOCKERS,
                &prevent_all_combat_damage(Objects::Each, PreventSide::By),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
