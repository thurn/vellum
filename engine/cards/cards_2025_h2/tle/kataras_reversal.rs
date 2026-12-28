// Generated from the card store by `just card header`: notes go below the end marker.
//! Katara's Reversal {2}{U}{U}
//! Instant
//!
//! Counter up to four target spells and/or abilities.
//! Untap up to four target artifacts and/or creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KatarasReversal
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to(4, TargetKind::SpellOrAbility, Filter::Any),
            TargetSpec::up_to(
                4,
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ),
        ])
        .effect(&sequence(&[
            counter(target()),
            Effect::Untap(nth_target(1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REVERSAL: &str = Card::KatarasReversal;
    const GUTTERSNIPE: &str = Card::Guttersnipe;
    const SHOCK: &str = Card::Shock;
    const ELK: &str = Prop::Vanilla;
    const RELIC: &str = Prop::Artifact;
    const ISLANDS: &[&str] = &[Card::Island; 4];
    const TAPPED: &[Permanent] = &[Permanent::new(ELK).tapped(), Permanent::new(RELIC).tapped()];

    /// `THEM` casts Shock at `ME` with Guttersnipe, whose trigger ("Whenever you cast an instant
    /// or sorcery spell, this creature deals 2 damage to each opponent.") goes above it.
    /// `ME` controls a tapped creature and a tapped artifact.
    const fn answering_shock(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[GUTTERSNIPE, SHOCK])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, ISLANDS)
            .permanents(P0, TAPPED)
            .hand(P0, &[REVERSAL])
            .battlefield(P1, &[GUTTERSNIPE, Card::Mountain])
            .hand(P1, &[SHOCK])
    }

    pub const SCENARIOS: &[Scenario] = &[
        answering_shock("Katara's Reversal counters a spell and an ability and untaps two")
            .actions(&[
                THEM.casts(SHOCK),
                THEM.targets_player(ME),
                ME.casts(REVERSAL),
                ME.target_count(2),
                // The ability is the only one left for the second target.
                ME.targets(SHOCK),
                ME.target_count(2),
                ME.targets(ELK),
                ME.targets(RELIC),
                stack(0),
                ME.life(20),
                THEM.has(Zone::Graveyard, SHOCK, 1),
                ME.tapped(ELK, 0),
                ME.tapped(RELIC, 0),
            ]),
        answering_shock("Katara's Reversal counters only the ability and untaps nothing").actions(
            &[
                THEM.casts(SHOCK),
                THEM.targets_player(ME),
                ME.casts(REVERSAL),
                ME.target_count(1),
                ME.targets(GUTTERSNIPE),
                ME.target_count(0),
                stack(1),
                ME.tapped(ELK, 1),
                ME.tapped(RELIC, 1),
                Resolve,
                ME.life(18),
            ],
        ),
        answering_shock("Katara's Reversal counters nothing and untaps one").actions(&[
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            ME.casts(REVERSAL),
            ME.target_count(0),
            ME.target_count(1),
            ME.targets(RELIC),
            stack(2),
            ME.tapped(ELK, 1),
            ME.tapped(RELIC, 0),
            Resolve,
            Resolve,
            ME.life(16),
        ]),
        Scenario::new("Katara's Reversal can be cast with no targets")
            .battlefield(P0, ISLANDS)
            .battlefield(P1, &[ELK])
            .hand(P0, &[REVERSAL])
            .actions(&[
                ME.casts(REVERSAL),
                ME.target_count(0),
                Resolve,
                ME.has(Zone::Graveyard, REVERSAL, 1),
            ]),
    ];
}
