// Generated from the card store by `just card header`: notes go below the end marker.
//! Zygon Infiltrator {2}{U}
//! Creature — Alien Shapeshifter Soldier, 3/2
//!
//! Body-print — {2}{U}: Tap another target creature and put a stun counter on it. This creature
//! becomes a copy of that creature for as long as that creature remains tapped. Activate only as a
//! sorcery. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Another target creature".
const ANOTHER: TargetSpec = TargetSpec::creature().other();
/// The creature stays tapped before the copy begins, so the copy lasts while it does.
const BODY_PRINT: Effect = sequence(&[
    Effect::Tap(target()),
    add_counters(target(), CounterKind::Stun, 1),
    become_copy(
        Objects::This,
        target(),
        Duration::WhileTapped(&target()),
    ),
]);

pub static CARD: CardDef = Printed::ZygonInfiltrator
    .abilities(&[Ability::activated(Cost::of(mana("{2}{U}"), &[]))
        .as_a_sorcery()
        .target(&ANOTHER)
        .effect(&BODY_PRINT)])
    .flavor_words(&[FlavorWord::new(0, "Body-print")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
