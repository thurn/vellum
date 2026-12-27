// Generated from the card store by `just card header`: notes go below the end marker.
//! Avacyn's Judgment {1}{R}
//! Sorcery
//!
//! Madness {X}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
//! Avacyn's Judgment deals 2 damage divided as you choose among any number of targets. If this
//! spell's madness cost was paid, it deals X damage divided as you choose among those permanents
//! and/or players instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

/// Two damage normally, or X damage if this spell's madness cost was paid.
static TOTAL: Amount = Amount::If {
    condition: &Condition::Paid(CastingKind::Madness),
    then: &Amount::X,
    otherwise: &Amount::Fixed(2),
};

pub static CARD: CardDef = Printed::AvacynsJudgment
    .casting(&[CastingOption::Madness(mana("{X}{R}"))])
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::PermanentOrPlayer,
                Filter::Types(
                    Types::CREATURE
                        .union(Types::PLANESWALKER)
                        .union(Types::BATTLE),
                ),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Of(&TOTAL),
                },
            }),
        Ability::madness(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JUDGMENT: &str = Card::AvacynsJudgment;
    const LOOTING: &str = Card::FaithlessLooting;
    const SHOCK: &str = Card::Shock;
    const FLIER: &str = Prop::Flier;
    const BEARS: &str = Card::GrizzlyBears;

    const fn share(n: u64) -> Action {
        ME.answers(DecisionKind::ChooseObject, Pick::Number { n })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("cast normally deals two damage to one target")
            .hand(P0, &[JUDGMENT])
            .battlefield(P0, &[Card::Mountain; 2])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(JUDGMENT),
                ME.target_count(1),
                ME.targets(BEARS),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.has(Zone::Graveyard, JUDGMENT, 1),
            ]),
        Scenario::new("cast normally divides two damage between two targets")
            .hand(P0, &[JUDGMENT])
            .battlefield(P0, &[Card::Mountain; 2])
            .battlefield(P1, &[FLIER])
            .actions(&[
                ME.casts(JUDGMENT),
                ME.target_count(2),
                ME.targets(FLIER),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Graveyard, FLIER, 1),
                THEM.life(19),
            ]),
        Scenario::new("cast for madness with X zero deals no damage")
            .interaction(&[LOOTING])
            .hand(P0, &[LOOTING, JUDGMENT])
            .library(P0, &[Card::Mountain; 2])
            .battlefield(P0, &[Card::Mountain; 2])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(LOOTING),
                Resolve,
                ME.picks(JUDGMENT),
                ME.yes(),
                THEM.controls(BEARS, 1),
                THEM.life(20),
                ME.has(Zone::Graveyard, JUDGMENT, 1),
            ]),
        Scenario::new("cast for madness divides X damage among multiple recipients")
            .interaction(&[LOOTING])
            .hand(P0, &[LOOTING, JUDGMENT])
            .library(P0, &[Card::Mountain; 2])
            .battlefield(P0, &[Card::Mountain; 6])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(LOOTING),
                Resolve,
                ME.picks(JUDGMENT),
                ME.yes(),
                ME.x(4),
                ME.target_count(2),
                ME.targets(BEARS),
                ME.targets_player(THEM),
                share(2),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                THEM.life(18),
                ME.has(Zone::Graveyard, JUDGMENT, 1),
            ]),
        Scenario::new("a target lost after announcing shares does not redistribute damage")
            .interaction(&[SHOCK])
            .hand(P0, &[JUDGMENT, SHOCK])
            .battlefield(P0, &[Card::Mountain; 3])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(JUDGMENT),
                ME.target_count(2),
                ME.targets(BEARS),
                ME.targets_player(THEM),
                ME.casts(SHOCK),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                THEM.life(19),
            ]),
    ];
}
