// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Tinkerer {1}{R}
//! Creature — Goblin Artificer, 1/2
//!
//! {R}, {T}: Destroy target artifact. That artifact deals damage equal to its mana value to this
//! creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinTinkerer
    .abilities(
        &[Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))
            .effect(&sequence(&[
                destroy(target()),
                damage_from(
                    target(),
                    &Recipients::Permanents(this()),
                    Amount::ManaValue(target()),
                ),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TINKERER: &str = Card::GoblinTinkerer;

    pub const SCENARIOS: &[Scenario] = &[
        // The destroyed artifact deals the damage as it last was (see CR 608.2h).
        Scenario::new("Goblin Tinkerer is dealt damage by the artifact it destroys")
            .battlefield(P0, &[TINKERER, Card::Mountain])
            .battlefield(P1, &[Card::MindStone])
            .interaction(&[Card::MindStone])
            .actions(&[
                ME.activates(TINKERER, 0),
                Resolve,
                THEM.has(Zone::Graveyard, Card::MindStone, 1),
                ME.has(Zone::Graveyard, TINKERER, 1),
            ]),
        Scenario::new("An indestructible artifact still deals Goblin Tinkerer damage")
            .battlefield(P0, &[TINKERER, Card::Mountain])
            .battlefield(P1, &[Card::DarksteelIngot])
            .interaction(&[Card::DarksteelIngot])
            .actions(&[
                ME.activates(TINKERER, 0),
                Resolve,
                THEM.has(Zone::Battlefield, Card::DarksteelIngot, 1),
                ME.has(Zone::Graveyard, TINKERER, 1),
            ]),
    ];
}
