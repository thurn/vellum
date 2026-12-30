// Generated from the card store by `just card header`: notes go below the end marker.
//! Secret Invasion {1}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, exile up to one target creature other than enchanted creature until this
//! Aura leaves the battlefield. Enchanted creature becomes a copy of that creature until this Aura
//! leaves the battlefield.
//! Enchanted creature has ward {2}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecretInvasion
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(creature_you_control())),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::OneOf(&Objects::AttachedTo)),
                ]),
            ))
            .effect(&sequence(&[
                exile_until_this_leaves(target()),
                become_copy(
                    Objects::AttachedTo,
                    target(),
                    Duration::WhileSource(SourceBound::UNTIL_LEAVES),
                ),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .wordings(&[Wording::of(1).refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .card();
#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INVASION: &str = Card::SecretInvasion;
    const BEARS: &str = Card::BalduvianBears;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Secret Invasion copies the exiled creature until it leaves the battlefield",
    )
    .battlefield(P0, &[BEARS, Card::Island, Card::Island, Card::Island])
    .battlefield(P1, &[GIANT])
    .hand(P0, &[INVASION])
    .actions(&[
        ME.casts(INVASION),
        Resolve,
        ME.target_count(1),
        Resolve,
        THEM.has(Zone::Exile, GIANT, 1),
        ME.controls(GIANT, 1),
        ME.controls(BEARS, 0),
    ])];
}
