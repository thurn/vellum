// Generated from the card store by `just card header`: notes go below the end marker.
//! The Endstone {7}
//! Legendary Artifact
//!
//! Whenever you play a land or cast a spell, draw a card.
//! At the beginning of your end step, your life total becomes half your starting life total,
//! rounded up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheEndstone
    .abilities(&[
        Ability::triggered(&Trigger::plays_from(Players::You, ZoneSet::ALL))
            .effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, you())).effect(&set_life(
            you(),
            Amount::Half {
                of: &Amount::StartingLife(Players::You),
                round_up: true,
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Endstone draws a card for a land played and for a spell cast")
            .battlefield(P0, &[Card::TheEndstone, Card::Forest])
            .hand(P0, &[Card::Forest, Prop::GreenCreature])
            .library(P0, &[Card::Swamp; 5])
            .actions(&[
                ME.plays(Card::Forest),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.casts(Prop::GreenCreature),
                stack(2),
                // The ability resolves before the spell.
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 2),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("The Endstone does nothing for an opponent's land or spell")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::TheEndstone])
            .battlefield(P1, &[Card::Forest])
            .hand(P1, &[Card::Forest, Prop::GreenCreature])
            .actions(&[
                THEM.plays(Card::Forest),
                stack(0),
                THEM.casts(Prop::GreenCreature),
                Resolve,
                THEM.controls(Prop::GreenCreature, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
