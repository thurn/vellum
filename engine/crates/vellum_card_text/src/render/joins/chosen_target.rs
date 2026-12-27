//! The "choose target ..." that leads into instructions whose first is about something else.

use crate::SpecIx;
use crate::continuous::{Duration, Modification};
use crate::effect::{Amount, Effect, Objects};
use crate::render::Ctx;
use crate::render::filters::Kind;

/// "-X/-X", where X is the number a player just chose to pay.
const SHRINK_BY_PAID: Modification =
    Modification::minus_pt_by(&Amount::ThatMany, &Amount::ThatMany);

impl Ctx {
    /// The lead-in when an instruction names a target before any earlier instruction did:
    /// "choose up to one target creature you don't control with flying. This creature gets
    /// +X/+0 until end of turn, then you may have it fight that creature". Oracle text says a
    /// target in a "choose" clause when the first instruction is about something else, as
    /// Kraul Harpooner's and Subtlety's do. Only a later fight needs it, because a fight says
    /// "that creature"; any other instruction names its own target ("Damage can't be prevented
    /// this turn. Stomp deals 2 damage to any target"). A later "-1/-1 for each {E} paid this
    /// way" needs it too, since it says "the creature". `None` when the first instruction names
    /// the ability's first target, or no later instruction needs it named first.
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
            || !after
                .iter()
                .any(|effect| fights_target(effect, first) || shrinks_by_paid(effect, first))
        {
            return None;
        }
        self.target(first).map(|phrase| format!("choose {phrase}"))
    }

    /// "The creature gets -1/-1 until end of turn for each {E} paid this way", of a target
    /// that "choose target creature" named first.
    pub(in crate::render) fn shrinks_by_paid(
        &mut self,
        objects: Objects,
        modifications: &[Modification],
        duration: Duration,
    ) -> Option<String> {
        let Objects::Target(n) = objects else {
            return None;
        };
        if modifications != [SHRINK_BY_PAID]
            || duration != Duration::EndOfTurn
            || self.mentioned.get(n.index()) != Some(&true)
            || self.paid_this_way.as_deref() != Some("the amount of {E} paid this way")
        {
            return None;
        }
        let filter = self.targets[n.index()].filter;
        let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        Some(format!(
            "the {noun} gets -1/-1 until end of turn for each {{E}} paid this way"
        ))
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

/// Whether `effect` makes the target `ix` smaller by the number just paid.
fn shrinks_by_paid(effect: &Effect, ix: SpecIx) -> bool {
    matches!(
        effect,
        Effect::Modify {
            objects: Objects::Target(n),
            modifications: [by],
            duration: Duration::EndOfTurn,
        } if *n == ix && *by == SHRINK_BY_PAID
    )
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
