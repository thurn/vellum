//! Permanents that change the types or the size of others as they enter: "As a historic permanent you
//! control enters, it becomes a 7/7 Dinosaur creature in addition to its other types"
//! ([`Rewrite::EnterModified`]). Also the ability a permanent has itself enter with
//! ([`Rewrite::EntersWithCountersAndAbility`]).
//!
//! Implements: none. The parent module owns the replacements of entering (see CR 614.12).

use vellum_card::Words;
use vellum_kernel::effects::LayerChange;
use vellum_kernel::filter::names_as_x;
use vellum_kernel::query::Copiable;
use vellum_kernel::reference::Permanent;
use vellum_kernel::store::Duration;

use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, Replaced, Replacement, Rewrite};
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::Move;
use crate::replacement::entry_choice::{EntryChange, changed_as_entered};
use crate::replacement::event::{Entry, ReplacementKind, Sink};
use crate::state::{GrantRef, State};
use crate::table::GameTable;

use super::{entering_player, selected_copy};

/// Notes on the entry of `proposal` each ability of a permanent that changes the object as it
/// enters, `copied` being what it chose to copy. It comes right after that choice and before every
/// other replacement of the entry, so that those see what enters: with "if a creature would enter
/// and it wasn't cast, exile it instead", an artifact that becomes a creature as it enters is exiled
/// (see [CR 616.1f]): "Once the chosen effect has been applied, this process is repeated (taking
/// into account only replacement or prevention effects that would now be applicable) until there are
/// no more left to apply."
///
/// One AND while no permanent has such an ability.
///
/// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
#[inline]
pub(super) fn modify<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    proposal: &mut Move<L>,
    copied: Option<Copiable<L>>,
) -> Result<(), Full> {
    if s.replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::EntersModified))
    {
        let copied = copied.or_else(|| selected_copy(sink, proposal.slot));
        modify_each(s, t, proposal, copied)?;
    }
    Ok(())
}

/// [`modify`] while a permanent has such an ability. Each filter is asked of the object as it would
/// exist on the battlefield with the changes found so far (see [CR 614.12]), again until no other
/// ability applies.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
#[cold]
#[inline(never)]
fn modify_each<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    proposal: &mut Move<L>,
    copied: Option<Copiable<L>>,
) -> Result<(), Full> {
    let slot = proposal.slot;
    let copied = copied.filter(|_| !proposal.entry.face.is_face_down());
    let controller = entering_player(s, slot, proposal.entry.controller);
    let enters = |_, a: &Ability, r: &'static Replacement| {
        if let Replaced::Enters { objects, .. } = r.replaces
            && matches!(r.rewrite, Rewrite::EnterModified(_))
            && a.kind() == AbilityKind::Replacement
        {
            Some((objects, r))
        } else {
            None
        }
    };
    loop {
        let mut again = false;
        for (p, _, a, (objects, replacement)) in
            super::super::replacements(s, t, ReplacementKind::EntersModified, enters)
        {
            if p == slot || proposal.entry.modified.contains(&Some(replacement)) {
                continue;
            }
            let as_it_enters = Entry {
                controller: Some(controller),
                ..proposal.entry
            };
            let (you, words) = (s.controller(p), s.words_of(p));
            let x = names_as_x(s, t, p, objects);
            if layers::entered(s, t, slot, as_it_enters, copied, |as_it_would_exist| {
                objects.matches_x(as_it_would_exist, t, slot, you, &words, x)
            })? {
                crate::coverage::hit(a);
                again |= proposal.entry.is_modified_by(replacement)?;
            }
        }
        if !again {
            return Ok(());
        }
    }
}

/// Starts what each of `modified` says on the permanent that just arrived, for as long as it stays
/// on the battlefield: the changes other permanents make to it, and the ability it enters with
/// itself. It begins with the arrival, so the permanent is never there without it.
#[cold]
#[inline(never)]
pub(crate) fn modified_as_entered<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    modified: impl IntoIterator<Item = Option<&'static Replacement>>,
) -> Result<(), Full> {
    let (card, face) = s.definition(permanent.slot()).record(t);
    for replacement in modified.into_iter().flatten() {
        if let Rewrite::EnterModified(modifications) = replacement.rewrite {
            let change = EntryChange {
                modifications,
                card,
                face,
            };
            changed_as_entered(s, t, permanent, change)?;
        } else if let Rewrite::EntersWithCountersAndAbility(_, _, index) = replacement.rewrite {
            // Its own face lists the ability. The effect starts now, so an effect that removes
            // abilities later removes it too (see CR 613.7b).
            let grant = GrantRef::<L>::on_face(t, card, face, index).grant;
            let one = s.permanents_in(Bitboard::single(permanent.slot()));
            let change = LayerChange::Grant(grant, Words::NONE);
            s.start_effect_on_set(card, one, &[change], Duration::Indefinite)?;
        }
    }
    Ok(())
}
