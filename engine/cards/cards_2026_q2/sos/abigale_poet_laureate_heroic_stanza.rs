// Generated from the card store by `just card header`: notes go below the end marker.
//! Abigale, Poet Laureate {1}{W}{B}
//! Legendary Creature — Bird Bard, 2/3
//!
//! Flying
//! Whenever you cast a creature spell, Abigale becomes prepared. (While it's prepared, you may cast
//! a copy of its spell. Doing so unprepares it.)
//!
//! Heroic Stanza {1}{W/B}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::AbigalePoetLaureateHeroicStanza,
    PrintedShape::AbigalePoetLaureate,
    &[
        Printed::AbigalePoetLaureate
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::casts(Players::You, creature())).effect(&PREPARE),
            ]),
        Printed::HeroicStanza.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Abigale is prepared once by two creature spells")
                .interaction(&[Card::GrizzlyBears])
                .battlefield(
                    P0,
                    &[
                        Card::AbigalePoetLaureateHeroicStanza,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[Card::GrizzlyBears; 2])
                .actions(&[
                    ME.has(Zone::Exile, "Heroic Stanza", 0),
                    ME.casts(Card::GrizzlyBears),
                    Resolve,
                    ME.has(Zone::Exile, "Heroic Stanza", 1),
                    Resolve,
                    ME.casts(Card::GrizzlyBears),
                    Resolve,
                    ME.has(Zone::Exile, "Heroic Stanza", 1),
                ]),
        ];
}
