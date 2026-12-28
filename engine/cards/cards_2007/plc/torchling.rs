// Generated from the card store by `just card header`: notes go below the end marker.
//! Torchling {3}{R}{R}
//! Creature — Shapeshifter, 3/3
//!
//! {R}: Untap this creature.
//! {R}: Target creature blocks this creature this turn if able.
//! {R}: Change the target of target spell that targets only this creature.
//! {1}: This creature gets +1/-1 until end of turn.
//! {1}: This creature gets -1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TARGETS_ONLY_THIS: Filter = Filter::Targets {
    what: &Recipients::Permanents(Objects::This),
    only: true,
};

pub static CARD: CardDef = Printed::Torchling
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&Effect::Untap(this())),
        Ability::activated(Cost::mana(mana("{R}")))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: this(),
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{R}")))
            .target(&TargetSpec::one(TargetKind::Spell, TARGETS_ONLY_THIS))
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeTheTarget,
            })),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(-1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
