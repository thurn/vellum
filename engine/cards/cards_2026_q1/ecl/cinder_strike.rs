// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Strike {R}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may blight 1. (You may put a -1/-1 counter on a
//! creature you control.)
//! Cinder Strike deals 2 damage to target creature. It deals 4 damage to that creature instead if
//! this spell's additional cost was paid.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderStrike
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::blight(1)],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Paid(CastingKind::Additional),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STRIKE: &str = Card::CinderStrike;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cinder Strike deals 2 damage when blight is not paid")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Mountain, Prop::Vanilla])
            .hand(P0, &[STRIKE])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(STRIKE),
                ME.targets(Prop::GreenWhiteCreature),
                ME.counters(Prop::Vanilla, CounterKind::MinusOne, 0),
                THEM.has(Zone::Battlefield, Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("Cinder Strike deals 4 damage when blight 1 is paid")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Mountain, Prop::Vanilla])
            .hand(P0, &[STRIKE])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: STRIKE,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.targets(Prop::GreenWhiteCreature),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
            ]),
    ];
}
