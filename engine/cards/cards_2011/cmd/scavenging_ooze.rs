// Generated from the card store by `just card header`: notes go below the end marker.
//! Scavenging Ooze {1}{G}
//! Creature — Ooze, 2/2
//!
//! {G}: Exile target card from a graveyard. If it was a creature card, put a +1/+1 counter on this
//! creature and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScavengingOoze
    .abilities(&[Ability::activated(Cost::mana(mana("{G}")))
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&sequence(&[
            exile(target()),
            if_then(
                Condition::Is(those(), Filter::Types(Types::CREATURE)),
                &sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    gain_life(you(), 1),
                ]),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
