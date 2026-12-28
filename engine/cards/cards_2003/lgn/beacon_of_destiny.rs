// Generated from the card store by `just card header`: notes go below the end marker.
//! Beacon of Destiny {1}{W}
//! Creature — Human Cleric, 1/3
//!
//! {T}: The next time a source of your choice would deal damage to you this turn, that damage is
//! dealt to this creature instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::BeaconOfDestiny
        .abilities(&[Ability::activated(Cost::TAP).effect(
            &redirect_next_event_from_chosen_source(Recipients::Permanents(this())),
        )])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The damage of a chosen Lightning Bolt is dealt to Beacon of Destiny")
                .interaction(&[BOLT])
                .battlefield(P0, &[Card::BeaconOfDestiny])
                .battlefield(P1, &[Card::Mountain])
                .hand(P1, &[BOLT])
                .actions(&[
                    ME.passes(),
                    THEM.casts(BOLT),
                    THEM.targets_player(ME),
                    ME.activates(Card::BeaconOfDestiny, 0),
                    Resolve,
                    ME.picks(BOLT),
                    Resolve,
                    ME.life(20),
                    ME.has(Zone::Graveyard, Card::BeaconOfDestiny, 1),
                ]),
        ];
}
