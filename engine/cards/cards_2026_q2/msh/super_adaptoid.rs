// Generated from the card store by `just card header`: notes go below the end marker.
//! Super-Adaptoid {2}
//! Legendary Artifact Creature — Robot Villain, */2
//!
//! Super-Adaptoid's power is equal to the number of legendary creatures you control.
//! Whenever Super-Adaptoid enters or attacks, choose another target creature. If that creature has
//! haste and Super-Adaptoid doesn't, put a haste counter on Super-Adaptoid. Do the same for flying,
//! first strike, double strike, deathtouch, indestructible, lifelink, menace, reach, trample, and
//! vigilance.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Choose another target creature. If that creature has haste and Super-Adaptoid doesn't, ..."
const COPY: Effect = Effect::Keyword(&KeywordEffect::CopyKeywordCounters {
    from: target(),
    to: this(),
    keywords: Keywords::HASTE
        .union(Keywords::FLYING)
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::DOUBLE_STRIKE)
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::INDESTRUCTIBLE)
        .union(Keywords::LIFELINK)
        .union(Keywords::MENACE)
        .union(Keywords::REACH)
        .union(Keywords::TRAMPLE)
        .union(Keywords::VIGILANCE),
});

const ANOTHER_CREATURE: TargetSpec = TargetSpec::creature().other();

pub static CARD: CardDef = Printed::SuperAdaptoid
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))))],
        }),
        when_enters(&COPY).target(&ANOTHER_CREATURE),
        whenever_attacks(&COPY)
            .target(&ANOTHER_CREATURE)
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ADAPTOID: &str = Card::SuperAdaptoid;
    const LIGHTNING: &str = Card::BallLightning;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "the haste counter Super-Adaptoid copies lets it attack the turn it enters",
    )
    .battlefield(P0, &[Card::Island, Card::Island])
    .hand(P0, &[ADAPTOID])
    .battlefield(P1, &[LIGHTNING])
    .interaction(&[LIGHTNING])
    .actions(&[
        ME.casts(ADAPTOID),
        Resolve,
        Resolve,
        ME.passes(),
        ME.attacks_with(ADAPTOID),
        Resolve,
        ME.passes(),
        THEM.answers(DecisionKind::Blocker, Pick::Done),
        advance_to(1, TurnStep::CombatDamage),
        THEM.life(19),
    ])];
}
