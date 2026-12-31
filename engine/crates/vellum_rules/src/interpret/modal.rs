//! Following the chosen instructions of a modal spell or ability.
//!
//! Implements: none. Follows the chosen modes in order.

use vellum_card::{AbilityKind, Behavior, Effect, Modal, SpecIx};

use crate::card::Flow;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Number, Queue, TargetRow};
use crate::resolution::Resolution;
use crate::state::{Shares, TARGETS, Target, TargetPlace, TargetPlaces, placed};

use super::run::Run;
use super::scene::Known;

/// What follows each instruction of the chosen modes: [`Run::carry_out`] as the spell resolves.
pub(super) type Carry<'f, 'a, L> =
    &'f mut dyn for<'c> FnMut(&mut Run<'c, 'a, L>, &'static Effect) -> Flow;

/// What is known of a spell's targets, by their places in its list, as each occurrence of a mode
/// begins. A later occurrence may name an object that an earlier one moved, and reads what it
/// was then (see [CR 608.2h]): "if it's no longer in that zone, or if the effect has moved it
/// from a public zone to a hidden zone, the effect uses the object's last known information."
/// Season of the Burrow's "Exile target nonland permanent. Its controller draws a card.", chosen
/// twice for one permanent, has its controller draw twice.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
struct LastKnown<L: Layout> {
    noted: TargetPlaces<L>,
    known: L::TargetRow<Known<L>, TARGETS>,
}

impl<L: Layout> LastKnown<L> {
    fn nothing() -> Self {
        LastKnown {
            noted: TargetPlaces::default(),
            known: L::TargetRow::empty(),
        }
    }

    /// Notes each legal target that is still the object it was.
    fn note<'a>(
        &mut self,
        game: &mut Game<'a, L>,
        resolution: &mut Resolution<'a, L>,
        targets: &[Target<L>],
        legal: &TargetPlaces<L>,
    ) -> Result<(), Full> {
        layers::refresh(game.state, game.table, game.sink)?;
        let run = Run::new(game, resolution);
        let scene = run.scene();
        for (place, target) in placed(targets) {
            if legal.contains(place)
                && let Some(object) = target.as_object()
                && scene.s.is_current(object)
            {
                *self.known.at_mut(place.index()) = scene.known(object.slot);
                self.noted.insert(place);
            }
        }
        Ok(())
    }
}

/// Carries out the one instruction that the chosen modes of `modal` each say of their target
/// ([`Modal::together`]), about every legal target of theirs at once.
#[cold]
#[inline(never)]
fn all_at_once<'a, L: Layout>(
    game: &mut Game<'a, L>,
    resolution: &mut Resolution<'a, L>,
    modal: &'static Modal,
    (targets, legal): (L::Queue<Target<L>, TARGETS>, TargetPlaces<L>),
    carry: Carry<'_, 'a, L>,
) -> Flow {
    let mode = &modal.modes[0];
    resolution.mode_specs = Some(mode.targets);
    resolution.entry.targets.clear();
    // The first word "target" of the instruction names what each mode targets.
    for &target in targets.as_slice() {
        (resolution.entry.targets).push_bounded(target.with_spec(SpecIx::new(0)));
    }
    resolution.legal = legal;
    carry(&mut Run::new(game, resolution), mode.effect)
}

/// See [CR 608.2c]: "The controller of the spell or ability follows its instructions in the
/// order written." See CR 700.2d: "If a particular mode is chosen multiple times, the spell
/// is treated as if that mode appeared that many times in sequence." See [CR 608.2b]:
/// "Otherwise, the spell or ability will resolve normally. Illegal targets, if any,
/// won't be affected by parts of a resolving spell's effect for which they're illegal."
/// The spell's resolution has already checked whether it has any legal targets. Each
/// occurrence then runs its instructions with only its legal targets available. A modal
/// triggered ability may have an instruction of its own to follow first, whichever mode was
/// chosen ([`vellum_card::Ability::choosing`]).
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
#[cold]
#[inline(never)]
pub(super) fn resolve<'a, L: Layout>(
    game: &mut Game<'a, L>,
    resolution: &mut Resolution<'a, L>,
    modal: &'static Modal,
    carry: Carry<'_, 'a, L>,
) -> Flow {
    let picks = game.state.entry_modes(&resolution.entry);
    if resolution.ability.kind() == AbilityKind::Triggered
        && let Behavior::Data(first) = resolution.ability.body()
    {
        super::data(game, resolution, first)?;
    }
    let targets = std::mem::take(&mut resolution.entry.targets);
    let legal = std::mem::take(&mut resolution.legal);
    let shares = std::mem::take(&mut resolution.damage_shares);
    if modal.choose.together {
        return all_at_once(game, resolution, modal, (targets, legal), carry);
    }
    let mut from = 0;
    let mut last_known = LastKnown::<L>::nothing();
    let remembers = picks.len() > 1 && !targets.is_empty();
    for mode in modal.chosen(picks) {
        let to = from + mode.targets.len();
        if remembers {
            last_known.note(game, resolution, targets.as_slice(), &legal)?;
        }
        let mut known = LastKnown::<L>::nothing();
        resolution.entry.targets.clear();
        resolution.legal = TargetPlaces::default();
        resolution.damage_shares = Shares::default();
        resolution.mode_specs = Some(mode.targets);
        for (place, target) in placed(targets.as_slice()) {
            let spec = target.spec().index();
            if (from..to).contains(&spec) {
                let local_place = TargetPlace::new(resolution.entry.targets.len());
                let share = shares.get(place);
                if !share.is_zero() {
                    resolution.damage_shares.record(local_place, share);
                }
                if legal.contains(place) {
                    resolution.legal.insert(local_place);
                }
                if last_known.noted.contains(place) {
                    known.noted.insert(local_place);
                    *known.known.at_mut(local_place.index()) =
                        last_known.known.as_slice()[place.index()];
                }
                let local = SpecIx::new(u8::try_from(spec - from).expect("a spec within one mode"));
                // This is a subset of the original entry's targets.
                resolution
                    .entry
                    .targets
                    .push_bounded(target.with_spec(local));
            }
        }
        // What the modes share comes first, with this mode's targets.
        if let Some(shared) = modal.shared {
            let mut run =
                Run::new(game, resolution).knowing(known.noted.clone(), known.known.clone());
            carry(&mut run, shared)?;
        }
        let mut run = Run::new(game, resolution).knowing(known.noted, known.known);
        carry(&mut run, mode.effect)?;
        from = to;
    }
    Ok(())
}
