// Generated from the card store by `just card header`: notes go below the end marker.
//! Kykar, Wind's Fury {1}{U}{R}{W}
//! Legendary Creature — Bird Wizard, 3/3
//!
//! Flying
//! Whenever you cast a noncreature spell, create a 1/1 white Spirit creature token with flying.
//! Sacrifice a Spirit: Add {R}.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kykar, Wind's Fury
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::KykarWindsFury
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, noncreature()))
                .effect(&create_tokens(you(), &SPIRIT, 1)),
            Ability::mana(
                Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Spirit))]),
                ManaSet::one(ManaColor::Red),
            ),
        ])
        .card()
        .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KYKAR: &str = Card::KykarWindsFury;

    pub const SCENARIOS: &[Scenario] = &[
        // The Spirit arrives before the spell resolves, and can be sacrificed for mana at once.
        Scenario::new("Kykar makes a Spirit that it can sacrifice for mana")
            .battlefield(P0, &[KYKAR, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Prop::Sorcery])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls("Spirit Token", 1),
                Resolve,
                ME.activates(KYKAR, 1),
                ME.controls("Spirit Token", 0),
            ]),
    ];
}
