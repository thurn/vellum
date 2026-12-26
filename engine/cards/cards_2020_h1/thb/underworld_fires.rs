// Generated from the card store by `just card header`: notes go below the end marker.
//! Underworld Fires {1}{R}
//! Sorcery
//!
//! Underworld Fires deals 1 damage to each creature and each planeswalker. If a permanent dealt
//! damage this way would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature and each planeswalker".
const EACH: Filter = Filter::Types(Types::CREATURE.union(Types::PLANESWALKER));

pub static CARD: CardDef = Printed::UnderworldFires
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(EACH)),
            amount: Amount::Fixed(1),
        },
        // "Those" are the permanents that were dealt damage, not one whose damage was prevented.
        exile_instead_if_dies_this_turn(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIRES: &str = Card::UnderworldFires;

    pub const SCENARIOS: &[Scenario] = &[
        // Its ruling: "if they would die for any reason that turn, they'll be exiled instead."
        Scenario::new("A creature Underworld Fires damaged is exiled when it dies later that turn")
            .interaction(&[Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[FIRES, Card::Murder])
            .actions(&[
                ME.casts(FIRES),
                Resolve,
                THEM.controls(Prop::GreenCreature, 1),
                ME.casts(Card::Murder),
                Resolve,
                THEM.has(Zone::Exile, Prop::GreenCreature, 1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 0),
            ]),
        // It was dealt no damage, so it dies as usual.
        Scenario::new("A creature that entered after Underworld Fires dies as usual")
            .interaction(&[Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[FIRES, Prop::GreenCreature, Card::Murder])
            .actions(&[
                ME.casts(FIRES),
                Resolve,
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.casts(Card::Murder),
                Resolve,
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.has(Zone::Exile, Prop::GreenCreature, 0),
            ]),
    ];
}
