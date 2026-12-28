// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksilver Dragon {4}{U}{U}
//! Creature — Dragon, 5/5
//!
//! Flying
//! {U}: If target spell has only one target and that target is this creature, change that spell's
//! target to another creature.
//! Morph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuicksilverDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .target(&TargetSpec::spell())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChangeSingleTargetToAnotherCreature {
                must_target_this: true,
            },
        }))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Quicksilver Dragon turns a spell that targets it onto another creature")
                .interaction(&[Card::LightningBolt])
                .battlefield(
                    P0,
                    &[Card::QuicksilverDragon, Card::Island, Card::GrizzlyBears],
                )
                .hand(P1, &[Card::LightningBolt])
                .battlefield(P1, &[Card::Mountain])
                .actions(&[
                    THEM.casts(Card::LightningBolt),
                    THEM.targets(Card::QuicksilverDragon),
                    ME.activates(Card::QuicksilverDragon, 0),
                    Resolve,
                    Resolve,
                    ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                    ME.controls(Card::QuicksilverDragon, 1),
                ]),
        ];
}
