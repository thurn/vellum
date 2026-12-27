// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksmith Rebel {3}{R}
//! Creature — Human Artificer, 3/2
//!
//! When this creature enters, target artifact you control gains "{T}: This artifact deals 2 damage
//! to any target" for as long as you control this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuicksmithRebel
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::WhileSource(SourceBound::YOU_CONTROL),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::Name)])])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("The grant ends when the Rebel dies")
        .battlefield(
            P0,
            &[
                Card::HowlingMine,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P0, &[Card::QuicksmithRebel, Card::LightningBolt])
        .interaction(&[Card::HowlingMine, Card::LightningBolt])
        .actions(&[
            ME.casts(Card::QuicksmithRebel),
            Resolve,
            Resolve,
            ME.can_activate(Card::HowlingMine, true),
            ME.casts(Card::LightningBolt),
            ME.targets(Card::QuicksmithRebel),
            Resolve,
            ME.can_activate(Card::HowlingMine, false),
        ])];
}
