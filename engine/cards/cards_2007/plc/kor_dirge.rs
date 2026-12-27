// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Dirge {2}{B}
//! Instant
//!
//! All damage that would be dealt this turn to target creature you control by a source of your
//! choice is dealt to another target creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorDirge
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[creature(), yours()])),
            TargetSpec::creature().distinct(),
        ])
        .effect(&redirect_all_from_chosen_source(
            Objects::Target(vellum_card::SpecIx::new(0)),
            Objects::Target(vellum_card::SpecIx::new(1)),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const BOLT: &str = Card::LightningBolt;
    const ACE: &str = Card::FencingAce;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Redirects a chosen Lightning Bolt's damage to another creature")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, BEARS])
            .hand(P0, &[Card::KorDirge])
            .battlefield(P1, &[Card::Mountain, GIANT])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets(BEARS),
                ME.casts(Card::KorDirge),
                Resolve,
                ME.picks(BOLT),
                Resolve,
                ME.controls(BEARS, 1),
                THEM.has(Zone::Graveyard, GIANT, 1),
            ]),
        Scenario::new("Redirects all combat damage from a double strike attacker")
            .interaction(&[ACE])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, BEARS])
            .hand(P0, &[Card::KorDirge])
            .battlefield(P1, &[ACE, BEARS])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(Card::KorDirge),
                ME.targets(BEARS),
                Resolve,
                ME.picks(ACE),
                THEM.attacks_with(ACE),
                THEM.done_attacking(),
                ME.chooses(DecisionKind::Blocker, BEARS),
                advance_to(2, TurnStep::PostcombatMain),
                ME.controls(BEARS, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("Damage that can't be prevented is still redirected")
            .interaction(&[Card::Shock, Card::SpiderPunk])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, BEARS])
            .hand(P0, &[Card::KorDirge])
            .battlefield(P1, &[Card::Mountain, Card::SpiderPunk, BEARS])
            .hand(P1, &[Card::Shock])
            .actions(&[
                ME.passes(),
                THEM.casts(Card::Shock),
                THEM.targets(BEARS),
                ME.casts(Card::KorDirge),
                ME.targets(BEARS),
                Resolve,
                ME.picks(Card::Shock),
                Resolve,
                ME.controls(BEARS, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("Damage is dealt as usual once the second target leaves")
            .interaction(&[BOLT, Card::MoggFanatic])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::SavannahLions,
                ],
            )
            .hand(P0, &[Card::KorDirge, BOLT])
            .battlefield(P1, &[Card::MoggFanatic, GIANT])
            .actions(&[
                ME.casts(Card::KorDirge),
                ME.targets(GIANT),
                Resolve,
                ME.picks(Card::MoggFanatic),
                ME.casts(BOLT),
                ME.targets(GIANT),
                Resolve,
                THEM.has(Zone::Graveyard, GIANT, 1),
                ME.passes(),
                THEM.activates(Card::MoggFanatic, 0),
                THEM.targets(Card::SavannahLions),
                ME.has(Zone::Graveyard, Card::SavannahLions, 1),
            ]),
    ];
}
