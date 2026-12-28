// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangleroot {3}
//! Artifact
//!
//! Whenever a player casts a creature spell, that player adds {G}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static CREATURE_SPELL: Filter = Filter::Types(Types::CREATURE);

pub static CARD: CardDef = Printed::Tangleroot
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, CREATURE_SPELL)).effect(
            &add_mana_of_kind(
                Players::ControllerOf(Objects::TriggeredOn),
                ManaColor::Green,
                Amount::Fixed(1),
            ),
        ),
    ])
    .card();
#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROOT: &str = Card::Tangleroot;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature spell's caster adds green mana")
            .battlefield(P0, &[ROOT, Card::Forest, Card::Forest])
            .hand(P0, &[BEARS])
            .actions(&[
                ME.casts(BEARS),
                Resolve,
                ME.mana(ManaColor::Green, 1),
                THEM.mana(ManaColor::Green, 0),
                Resolve,
                ME.has(Zone::Battlefield, BEARS, 1),
            ]),
        Scenario::new("an opponent's creature spell gives the opponent the mana")
            .battlefield(P0, &[ROOT])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .hand(P1, &[BEARS])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(BEARS),
                Resolve,
                THEM.mana(ManaColor::Green, 1),
                ME.mana(ManaColor::Green, 0),
                Resolve,
                THEM.has(Zone::Battlefield, BEARS, 1),
            ]),
    ];
}
