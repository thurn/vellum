// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Coil {1}{R}
//! Sorcery
//!
//! Lava Coil deals 4 damage to target creature. If that creature would die this turn, exile it
//! instead.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaCoil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COIL: &str = Card::LavaCoil;
    /// A 4/4 that 4 damage kills and 3 does not.
    const ELEMENTAL: &str = Card::AirElemental;
    /// A 3/5 that 4 damage leaves alive and 5 kills.
    const MASTODON: &str = Card::SiegeMastodon;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Lava Coil exiles the creature its 4 damage kills")
            .hand(P0, &[COIL])
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .battlefield(P1, &[ELEMENTAL])
            .actions(&[
                ME.casts(COIL),
                Resolve,
                THEM.has(Zone::Exile, ELEMENTAL, 1),
                THEM.has(Zone::Graveyard, ELEMENTAL, 0),
            ]),
        // The replacement covers only dying: a creature that survives and is then put into
        // its owner's library goes there, not to exile.
        Scenario::new(
            "A creature that survives Lava Coil and then leaves another way is not exiled",
        )
        .hand(P0, &[COIL, Prop::Sorcery])
        .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Plains])
        .battlefield(P1, &[MASTODON])
        .actions(&[
            ME.casts(COIL),
            Resolve,
            THEM.has(Zone::Battlefield, MASTODON, 1),
            ME.casts(Prop::Sorcery),
            Resolve,
            THEM.has(Zone::Library, MASTODON, 1),
            THEM.has(Zone::Exile, MASTODON, 0),
        ]),
    ];
}
