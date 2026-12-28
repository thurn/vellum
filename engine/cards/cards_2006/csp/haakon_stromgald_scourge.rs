// Generated from the card store by `just card header`: notes go below the end marker.
//! Haakon, Stromgald Scourge {1}{B}{B}
//! Legendary Creature — Zombie Knight, 3/3
//!
//! You may cast this card from your graveyard, but not from anywhere else.
//! As long as Haakon is on the battlefield, you may cast Knight spells from your graveyard.
//! When Haakon dies, you lose 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaakonStromgaldScourge
    .cast_only_from(Zone::Graveyard)
    .abilities(&[
        Ability::cast_self_from(Zone::Graveyard),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromGraveyard {
                spells: Filter::Subtype(Subtype::Knight),
                parts: &[],
                enters_with: None,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DIES).effect(&lose_life(you(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HAAKON: &str = Card::HaakonStromgaldScourge;
    const KNIGHT: &str = Card::YouthfulKnight;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Haakon is cast from the graveyard, then a Knight beside it")
            .interaction(&[KNIGHT])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .graveyard(P0, &[HAAKON, KNIGHT])
            .actions(&[
                ME.casts(HAAKON),
                Resolve,
                ME.casts(KNIGHT),
                Resolve,
                ME.controls(HAAKON, 1),
                ME.controls(KNIGHT, 1),
            ]),
        Scenario::new("Haakon dying loses its controller 2 life")
            .interaction(&[BOLT])
            .battlefield(P0, &[HAAKON, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(HAAKON),
                Resolve,
                Resolve,
                ME.life(18),
                ME.has(Zone::Graveyard, HAAKON, 1),
            ]),
    ];
}
