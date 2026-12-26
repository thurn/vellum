//! The "choose target ..." that leads into instructions whose first is about something else.

use crate::SpecIx;
use crate::effect::{Effect, Objects};
use crate::render::Ctx;

impl Ctx {
    /// The lead-in when an instruction names a target before any earlier instruction did:
    /// "choose up to one target creature you don't control with flying. This creature gets
    /// +X/+0 until end of turn, then you may have it fight that creature". Oracle text says a
    /// target in a "choose" clause when the first instruction is about something else, as
    /// Kraul Harpooner's and Subtlety's do. Only a later fight needs it, because a fight says
    /// "that creature"; any other instruction names its own target ("Damage can't be prevented
    /// this turn. Stomp deals 2 damage to any target"). `None` when the first instruction names
    /// the ability's first target, or no later fight does.
    pub(in crate::render) fn choose_unmentioned_target(
        &mut self,
        effects: &[Effect],
    ) -> Option<String> {
        let first = SpecIx::new(0);
        let [before, after @ ..] = effects else {
            return None;
        };
        if self.mentioned.first() != Some(&false)
            || names_target(before, first)
            || !after.iter().any(|effect| fights_target(effect, first))
        {
            return None;
        }
        self.target(first).map(|phrase| format!("choose {phrase}"))
    }
}

/// Whether `effect`, or an instruction inside it that is optional, is a fight with the target `ix`.
fn fights_target(effect: &Effect, ix: SpecIx) -> bool {
    if let Effect::May { effect, .. } = effect {
        return fights_target(effect, ix);
    }
    if let Effect::Sequence(effects) = effect {
        return effects.iter().any(|effect| fights_target(effect, ix));
    }
    matches!(effect, Effect::Fight(_, Objects::Target(n)) if *n == ix)
}

/// Whether `effect`, or an instruction inside it that is optional, acts on the target `ix`.
fn names_target(effect: &Effect, ix: SpecIx) -> bool {
    if let Effect::May { effect, .. } = effect {
        return names_target(effect, ix);
    }
    if let Effect::Sequence(effects) = effect {
        return effects.iter().any(|effect| names_target(effect, ix));
    }
    let operands = effect.operands();
    [operands.objects, operands.to]
        .into_iter()
        .flatten()
        .any(|objects| *objects == Objects::Target(ix))
}
