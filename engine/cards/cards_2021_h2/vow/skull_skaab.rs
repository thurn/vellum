// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull Skaab {U}{B}
//! Creature — Zombie, 2/2
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! Whenever a creature you control exploits a nontoken creature, create a 2/2 black Zombie creature
//! token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::SkullSkaab
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(&Trigger::of(
            TriggerEvent::ExploitsMatching(&Filter::All(&[
                creature(),
                Filter::Not(&Filter::Token),
            ])),
            vellum_card::Subject::A(creature_you_control()),
        ))
        .effect(&create_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SKAAB: &str = Card::SkullSkaab;

    pub const SCENARIOS: &[Scenario] = &[
        // It left the battlefield with the exploit, and still exploited a nontoken creature.
        Scenario::new("Skull Skaab exploiting itself makes a Zombie")
            .hand(P0, &[SKAAB])
            .battlefield(P0, &[Card::Island, Card::Swamp])
            .actions(&[
                ME.casts(SKAAB),
                Resolve,
                Resolve,
                ME.picks_up_to(SKAAB),
                Resolve,
                ME.has(Zone::Graveyard, SKAAB, 1),
                ME.controls("Zombie Token", 1),
            ]),
    ];
}
