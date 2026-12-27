// Generated from the card store by `just card header`: notes go below the end marker.
//! Precursor Golem {5}
//! Artifact Creature — Golem, 3/3
//!
//! When this creature enters, create two 3/3 colorless Golem artifact creature tokens.
//! Whenever a player casts an instant or sorcery spell that targets only a single Golem, that
//! player copies that spell for each other Golem that spell could target. Each copy targets a
//! different one of those Golems.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Precursor Golem
static GOLEM: CardDef = Token::GolemToken.card();

const GOLEMS: Objects = permanents(Filter::Subtype(Subtype::Golem));

/// "An instant or sorcery spell that targets only a single Golem".
const AIMED_AT_ONE: Trigger = Trigger::casts(
    Players::EachPlayer,
    Filter::All(&[
        instant_or_sorcery(),
        Filter::Targets {
            what: &Recipients::Permanents(GOLEMS),
            only: true,
        },
    ]),
);

/// "Each other Golem that spell could target": the effect leaves out the one it targets.
static COPY: Effect = Effect::OnStack(StackEffect::CopyForEachLegal {
    of: Objects::TriggeredOn,
    among: &permanents(Filter::All(&[
        Filter::Subtype(Subtype::Golem),
        Filter::CouldBeTargetedBy(&Objects::TriggeredOn),
    ])),
});

pub static CARD: CardDef = Printed::PrecursorGolem
    .abilities(&[
        when_enters(&create_tokens(you(), &GOLEM, 2)),
        Ability::triggered(&AIMED_AT_ONE).effect(&COPY),
    ])
    .card()
    .creating(&[&GOLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
