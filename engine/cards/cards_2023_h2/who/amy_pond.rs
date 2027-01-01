// Generated from the card store by `just card header`: notes go below the end marker.
//! Amy Pond {2}{R}
//! Legendary Creature — Human, 2/2
//!
//! Partner with Rory Williams (When this creature enters, target player may put Rory into their
//! hand from their library, then shuffle.)
//! Whenever Amy Pond deals combat damage to a player, choose a suspended card you own and remove
//! that many time counters from it.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A suspended card you own".
const SUSPENDED: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[Filter::Suspended, Filter::Owned(&Players::You)]),
};

pub static CARD: CardDef = Printed::AmyPond
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Rory Williams")),
        partner_with_trigger(&may(target_player(), &partner_with_search("Rory Williams"))),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            choose(you(), SUSPENDED, Prompt::new(Purpose::Choose).most(1)),
            Effect::Counters(CounterEffect::RemoveCounters {
                objects: those(),
                kind: Some(CounterKind::Time),
                count: Amount::Carried,
                up_to: false,
            }),
        ])),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
