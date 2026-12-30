//! "Can't be the target of spells that can target only Walls or of abilities that can target
//! only Walls" ([`vellum_card::Governed::CantBeTargetedByOnly`]): finding the printed spell or
//! ability that a target word is part of, and asking all of its target words.
//!
//! Implements: none. Reads printed target words for the parent module (see CR 115.1).

use vellum_card::{Ability, FaceIx, Filter};

use super::{GameTable, Layout, State};
use crate::card::TargetSpec;
use crate::state::ObjectRef;

/// Whether the spell or ability that is choosing or checking a target for `spec` can target only
/// permanents that `what` accepts. `spell` is the spell, with the face it is or is being cast
/// as, and `source` the source of the ability.
///
/// The answer is of the whole text (see [CR 115.1]), so the spell or ability is found by its
/// target word: among the spell's face, or the abilities of the source and its entries on the
/// stack. A copy being made has no source yet, so every entry is asked, the original among them. Where the same word is part of more
/// than one of those, all of them must be so limited. Only a game with such a rule asks.
///
/// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(crate) fn can_target_only<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    spell: Option<(L::Slot, FaceIx)>,
    source: Option<ObjectRef<L>>,
    what: &Filter,
) -> bool {
    let mut answer = None;
    let mut ask = |ability: &Ability| {
        if has_word(ability, spec)
            && let Some(only) = ability.can_target_only(what)
        {
            answer = Some(answer.unwrap_or(true) && only);
        }
    };
    if let Some((slot, face)) = spell {
        let face = s.copiable(slot).turned(t, face).face(t);
        face.abilities.iter().for_each(&mut ask);
    } else {
        if let Some(source) = source {
            for (_, ability) in s.abilities(t, source.slot) {
                ask(ability);
            }
        }
        for entry in s.stack() {
            if (source.is_none() || entry.source() == source)
                && let Some(ability) = entry.ability_in(t)
            {
                ask(ability);
            }
        }
    }
    answer == Some(true)
}

/// Whether `spec` is one of the target words of `ability`, in any of its modes.
fn has_word(ability: &Ability, spec: &TargetSpec) -> bool {
    let among = |specs: &[TargetSpec]| specs.iter().any(|word| word == spec);
    match ability.targets_or_modes() {
        Ok(specs) => among(specs),
        Err(modal) => modal.modes.iter().any(|mode| among(mode.targets)),
    }
}
