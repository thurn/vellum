// Generated from the card store by `just card header`: notes go below the end marker.
//! Overmaster {R}
//! Sorcery
//!
//! The next instant or sorcery spell you cast this turn can't be countered.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overmaster
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keyword(&KeywordEffect::NextSpell(
            NextSpellEffect::NextSpellMayFlash(NextSpellFlash {
                players: you(),
                flash: &RuleChange {
                    players: Players::You,
                    what: Governed::CastSpells(Filter::Types(Types::INSTANT.union(Types::SORCERY))),
                    when: When::AsUsual,
                },
                cant_be_countered: true,
                enters_with: None,
            }),
        )),
        draw(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OVERMASTER: &str = Card::Overmaster;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature spell is neither an instant nor a sorcery, so the effect waits past it and
        // protects the sorcery cast afterwards.
        Scenario::new("Overmaster waits past a creature spell for the next sorcery")
            .battlefield(
                P0,
                &[Card::Mountain, Card::Forest, Card::Forest, Card::Plains],
            )
            .hand(P0, &[OVERMASTER, Prop::GreenCreature, Prop::Sorcery])
            .library(P0, &[Card::Island, Card::Island])
            .battlefield(
                P1,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .hand(P1, &[Prop::Instant, Prop::Instant])
            .actions(&[
                ME.casts(OVERMASTER),
                Resolve,
                ME.casts(Prop::GreenCreature),
                THEM.casts(Prop::Instant),
                Resolve,
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.casts(Prop::Sorcery),
                THEM.casts(Prop::Instant),
                Resolve,
                // The counterspell did nothing, so the sorcery resolved after it.
                THEM.has(Zone::Graveyard, Prop::Instant, 2),
                THEM.controls(Prop::Vanilla, 0),
            ]),
    ];
}
