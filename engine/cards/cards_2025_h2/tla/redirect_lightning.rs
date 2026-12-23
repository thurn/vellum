// Generated from the card store by `just card header`: notes go below the end marker.
//! Redirect Lightning {R}
//! Instant — Lesson
//!
//! As an additional cost to cast this spell, pay 5 life or pay {2}.
//! Change the target of target spell or ability with a single target.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedirectLightning
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::Life(5)]),
        Cost::mana(mana("{2}")),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell_or_ability().with_a_single_target())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChangeTheTarget,
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REDIRECT: &str = Card::RedirectLightning;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // One Mountain can't pay {2} as well as {R}, so the additional cost is 5 life. The
        // opponent's Lightning Bolt then kills their own creature.
        Scenario::new("Redirect Lightning turns a spell onto its caster's creature")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Mountain, Prop::Vanilla])
            .hand(P0, &[REDIRECT])
            .battlefield(P1, &[Card::Mountain, Prop::GreenCreature])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(Prop::Vanilla),
                ME.casts(REDIRECT),
                Resolve,
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.life(15),
                ME.controls(Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
    ];
}
