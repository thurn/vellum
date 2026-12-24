// Generated from the card store by `just card header`: notes go below the end marker.
//! Boneyard Desecrator {3}{B}
//! Creature — Zombie Mercenary, 3/4
//!
//! Menace
//! {1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature. If an outlaw was
//! sacrificed this way, create a Treasure token. (Assassins, Mercenaries, Pirates, Rogues, and
//! Warlocks are outlaws.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::BoneyardDesecrator
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        if_then(
            Condition::Is(Objects::Paid(CostAction::Sacrifice), Filter::OUTLAW),
            &create_tokens(you(), &TREASURE, 1),
        ),
    ]))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DESECRATOR: &str = Card::BoneyardDesecrator;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Boneyard Desecrator makes a Treasure for a sacrificed outlaw")
            .battlefield(
                P0,
                &[DESECRATOR, Prop::FlashCreature, Card::Swamp, Card::Swamp],
            )
            .actions(&[
                ME.activates(DESECRATOR, 0),
                Resolve,
                ME.has(Zone::Battlefield, "Treasure Token", 1),
            ]),
        Scenario::new("Boneyard Desecrator makes no Treasure for another creature")
            .battlefield(P0, &[DESECRATOR, Prop::Vanilla, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.activates(DESECRATOR, 0),
                Resolve,
                ME.has(Zone::Battlefield, "Treasure Token", 0),
            ]),
    ];
}
