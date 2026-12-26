// Generated from the card store by `just card header`: notes go below the end marker.
//! Arc Spitter {1}
//! Artifact — Equipment
//!
//! Equipped creature has "{1}: This creature deals 1 damage to target creature that's blocking it."
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcSpitter
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::It)])])
    .grants(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPITTER: &str = Card::ArcSpitter;

    pub const SCENARIOS: &[Scenario] = &[
        // The equipped creature is the source, so "it" is that creature and not the Equipment.
        Scenario::new("The creature equipped with Arc Spitter shoots one of its two blockers")
            .battlefield(P0, &[SPITTER, Prop::Vanilla, Card::Plains, Card::Plains])
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature])
            .actions(&[
                ME.activates(SPITTER, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.activates_granted(Prop::Vanilla, 0),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
