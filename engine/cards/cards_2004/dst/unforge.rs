// Generated from the card store by `just card header`: notes go below the end marker.
//! Unforge {2}{R}
//! Instant
//!
//! Destroy target Equipment. If that Equipment was attached to a creature, Unforge deals 2 damage
//! to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Unforge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Subtype(Subtype::Equipment)))
        .effect(&sequence(&[
            destroy(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(host_of_target(0)),
                amount: Amount::Fixed(2),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature loses the Equipment's bonus first, and then takes the damage.
        Scenario::new("Unforge damages the creature the Equipment was attached to")
            .hand(P0, &[Card::Unforge])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Prop::Equipment,
                    Prop::Vanilla,
                ],
            )
            .actions(&[
                ME.activates(Prop::Equipment, 1),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                ME.casts(Card::Unforge),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Equipment, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
