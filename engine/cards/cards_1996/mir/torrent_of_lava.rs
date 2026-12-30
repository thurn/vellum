// Generated from the card store by `just card header`: notes go below the end marker.
//! Torrent of Lava {X}{R}{R}
//! Sorcery
//!
//! Torrent of Lava deals X damage to each creature without flying.
//! As long as Torrent of Lava is on the stack, each creature has "{T}: Prevent the next 1 damage
//! that would be dealt to this creature by Torrent of Lava this turn."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "{T}: Prevent the next 1 damage that would be dealt to this creature by Torrent of Lava this
/// turn."
const SHIELD: Ability =
    Ability::activated(Cost::TAP).effect(&prevent_next_from_to(1, Objects::Granter, this()));

pub static CARD: CardDef = Printed::TorrentOfLava
    .abilities(&[
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::X,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature()),
            condition: None,
            modifications: &[Modification::Grant(GrantIx::new(0))],
        })
        .on_the_stack(),
    ])
    .grants(&[SHIELD])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TORRENT: &str = Card::TorrentOfLava;
    const BEARS: &str = Prop::GreenCreature;
    const LIONS: &str = Prop::Vanilla;

    const FLOOD: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Mountain; 4])
        .hand(P0, &[TORRENT])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        FLOOD
            .titled("a creature that taps in response is dealt 1 less damage")
            .battlefield(P1, &[BEARS, LIONS])
            .actions(&[
                ME.casts(TORRENT),
                ME.x(2),
                THEM.activates_granted(BEARS, 0),
                Resolve,
                Resolve,
                THEM.controls(BEARS, 1),
                THEM.tapped(BEARS, 1),
                THEM.has(Zone::Graveyard, LIONS, 1),
            ]),
        FLOOD
            .titled("the ability is gone once Torrent of Lava has left the stack")
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(TORRENT),
                ME.x(2),
                Resolve,
                THEM.controls(Prop::GreenWhiteCreature, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.can_activate(Prop::GreenWhiteCreature, false),
            ]),
    ];
}
