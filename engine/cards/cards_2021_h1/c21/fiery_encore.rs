// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Encore {4}{R}
//! Sorcery
//!
//! Discard a card, then draw a card. When you discard a nonland card this way, Fiery Encore deals
//! damage equal to that card's mana value to target creature or planeswalker.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryEncore
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            discard(you(), 1),
            draw(you(), 1),
            reflexive_carrying(
                Condition::Is(Objects::Discarded, Filter::Not(&Filter::Types(Types::LAND))),
                1,
                &Amount::ManaValue(Objects::Discarded),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::Types(
                Types::CREATURE.union(Types::PLANESWALKER),
            )))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Carried,
            }),
        Ability::storm(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ENCORE: &str = Card::FieryEncore;
    const ELEMENTAL: &str = Card::AirElemental;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Fiery Encore deals the discarded card's mana value to a creature")
            .interaction(&[ELEMENTAL])
            .battlefield(P0, &[Card::Mountain; 5])
            .hand(P0, &[ENCORE, ELEMENTAL])
            .library(P0, &[Card::Island])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(ENCORE),
                // Storm, with no spell before this one, then the spell.
                Resolve,
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, ELEMENTAL, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                THEM.controls(Prop::GreenWhiteCreature, 0),
            ]),
        Scenario::new("Fiery Encore deals no damage for a discarded land")
            .battlefield(P0, &[Card::Mountain; 5])
            .hand(P0, &[ENCORE, Card::Forest])
            .library(P0, &[Card::Island])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(ENCORE),
                Resolve,
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, Card::Forest, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("Fiery Encore with no card to discard only draws")
            .battlefield(P0, &[Card::Mountain; 5])
            .hand(P0, &[ENCORE])
            .library(P0, &[Card::Island])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(ENCORE),
                Resolve,
                Resolve,
                stack(0),
                ME.has(Zone::Hand, Card::Island, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
        // The storm copy discards first, and only the discard of a nonland card deals damage.
        Scenario::new("Fiery Encore's storm copy discards and deals damage on its own")
            .interaction(&[ELEMENTAL, Card::Shock])
            .battlefield(P0, &[Card::Mountain; 6])
            .hand(P0, &[Card::Shock, ENCORE, ELEMENTAL])
            .library(P0, &[Card::Forest, Card::Island])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(Card::Shock),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(ENCORE),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, ELEMENTAL, 1),
                ME.has(Zone::Graveyard, Card::Forest, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                THEM.controls(Prop::GreenWhiteCreature, 0),
            ]),
    ];
}
