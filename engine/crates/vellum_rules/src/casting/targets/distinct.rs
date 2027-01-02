//! "Another target" among the targets of one ability, or of one mode of a modal spell
//! ([`TargetSpec::distinct`]): what an earlier target chose can't be chosen for it, though a
//! spell may otherwise choose one object for each of its target words (see CR 115.3). Bond of
//! Passion's "any other target" and Consume Strength's "another target creature".
//!
//! The specs from the first through the last distinct one are linked: the rules ask whether
//! they can all be filled with different choices before the spell is cast, offer for an
//! earlier spec only choices that leave the later ones fillable, and take the earlier choices
//! out of a distinct spec's options, as targets are chosen, changed or chosen anew for a copy.
//! Everything here is out of line and runs only for an ability with a distinct spec.
//!
//! Implements: none. Applies the parent module's rule on one target for several target words.

use vellum_card::check::MOST_LINKED;
use vellum_card::{Modal, ModePicks, SpecIx, TargetSpec, Words};
use vellum_kernel::UnsignedNumber as _;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{CastStep, Casting, ObjectRef, StackEntry, State, Target, TargetPlace, placed};
use crate::table::GameTable;

use super::paid::required;
use super::{Itself, TargetSet, candidates_through, entry_candidates};

/// How many of `specs` are linked by distinctness: through the last distinct one. None when
/// no spec is distinct, which a single spec never is.
#[inline]
pub(in crate::casting) fn linked(specs: &[TargetSpec]) -> Option<usize> {
    if specs.len() < 2 {
        return None;
    }
    linked_of_several(specs)
}

/// [`linked`] of two or more specs, out of line, so that the many abilities with one spec
/// test only its length.
#[cold]
#[inline(never)]
fn linked_of_several(specs: &[TargetSpec]) -> Option<usize> {
    specs
        .iter()
        .rposition(|spec| spec.distinct)
        .map(|last| last + 1)
}

/// Whether a spec after the one at `spec` among the targets of `entry`, in the same ability or
/// mode, is distinct, so that the choice for `spec` must leave it something to choose.
#[inline]
pub(super) fn later<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: SpecIx,
) -> bool {
    match entry
        .ability_in(t)
        .map(vellum_card::Ability::targets_or_modes)
    {
        Some(Ok(specs)) => linked(specs).is_some_and(|n| spec.index() + 1 < n),
        Some(Err(_)) => later_in_mode(s, t, entry, spec),
        None => false,
    }
}

/// [`later`] for a modal spell, whose specs are its chosen modes' in turn.
#[cold]
#[inline(never)]
fn later_in_mode<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: SpecIx,
) -> bool {
    group(s, t, entry, spec)
        .is_some_and(|(specs, start)| linked(specs).is_some_and(|n| spec.index() + 1 < start + n))
}

/// The specs of the ability or chosen mode that holds the spec at `spec` among the targets of
/// `entry`, and the index of the first of them among those targets. A modal spell numbers its
/// chosen modes' specs in turn (see [`vellum_card::Modal::target`]). None for the target of a
/// card spliced onto the spell.
pub(super) fn group<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: SpecIx,
) -> Option<(&'static [TargetSpec], usize)> {
    match entry.ability_in(t)?.targets_or_modes() {
        Ok(specs) => (spec.index() < specs.len()).then_some((specs, 0)),
        Err(modal) => {
            let mut start = 0;
            for mode in modal.chosen(s.entry_modes(entry)) {
                if spec.index() < start + mode.targets.len() {
                    return Some((mode.targets, start));
                }
                start += mode.targets.len();
            }
            None
        }
    }
}

/// Whether the first `n` of `specs`, the linked ones ([`linked`]), can be filled with
/// different choices: by Hall's condition, every subset of them has at least as many
/// candidates among them as they need together ([`TargetSpec::required`]). At most
/// [`MOST_LINKED`] specs are linked, so this is at most thirty-two unions.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn fillable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    specs: &[TargetSpec],
    n: usize,
    you: Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
    words: Words,
) -> bool {
    let mut sets = [(TargetSet::<L>::empty(), 0); MOST_LINKED];
    for (place, spec) in sets.iter_mut().zip(&specs[..n.min(MOST_LINKED)]) {
        *place = (
            candidates_through(s, t, spec, you, itself, x, source, words),
            u8::try_from(required(s, t, spec, itself, x)).unwrap_or(u8::MAX),
        );
    }
    hall(s, &sets[..n.min(MOST_LINKED)], TargetSet::empty())
}

/// The candidates and total demand of each nonempty subset of the linked specs.
fn subsets<L: Layout>(sets: &[(TargetSet<L>, u8)]) -> impl Iterator<Item = (TargetSet<L>, u64)> {
    (1u32..1 << sets.len()).map(|subset| {
        let mut union = TargetSet::empty();
        let mut need = 0u64;
        for (i, &(set, required)) in sets.iter().enumerate() {
            if subset & (1 << i) != 0 {
                union = union.or(set);
                need += u64::from(required);
            }
        }
        (union, need)
    })
}

/// Hall's condition over `sets`, each a spec's candidates and how many it needs, with
/// `taken` already chosen and out of all of them.
fn hall<L: Layout>(s: &State<L>, sets: &[(TargetSet<L>, u8)], taken: TargetSet<L>) -> bool {
    subsets(sets).all(|(union, need)| need == 0 || union.minus(taken).count(s) >= need)
}

/// Narrows `set`, the options of the spec at `c.spec` of the top of the stack, `entry`, as its
/// targets are announced: a distinct spec loses what earlier specs of its ability or mode
/// chose, and any spec keeps only the options that leave the later linked specs fillable with
/// different choices, so that the spell is never left with a target it can't choose.
/// At the count decision, returns how many targets the spec can take alongside the later
/// ones. Otherwise the count is unrestricted.
#[cold]
#[inline(never)]
pub(super) fn announce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    itself: Itself<L>,
    set: &mut TargetSet<L>,
) -> u64 {
    let spec = c.spec;
    let Some((specs, start)) = group(s, t, entry, spec) else {
        return u64::MAX;
    };
    let local = spec.index() - start;
    let mut earlier = TargetSet::empty();
    let mut own = TargetSet::empty();
    for &target in entry.targets.iter() {
        let at = target.spec().index();
        if (start..spec.index()).contains(&at) {
            earlier.add(target);
        } else if at == spec.index() {
            own.add(target);
        }
    }
    if specs[local].distinct {
        *set = set.minus(earlier);
    }
    let n = linked(specs).unwrap_or(0).min(MOST_LINKED);
    if local + 1 >= n {
        return u64::MAX;
    }
    let mut later = [(TargetSet::<L>::empty(), 0); MOST_LINKED];
    for (place, spec) in later.iter_mut().zip(&specs[local + 1..n]) {
        *place = (
            entry_candidates(s, t, entry, spec, itself),
            required(s, t, spec, itself, entry.x.to_u64())
                .try_into()
                .unwrap_or(u8::MAX),
        );
    }
    let later = &later[..n - local - 1];
    let taken = earlier.or(own);
    // See CR 601.2c: "the player announces how many targets they will choose before they
    // announce those targets." Each option may work alone without all working together.
    // For each subset of later specs, add this spec to the subset and reserve the targets
    // the others need. The smallest number left is the most this spec can take.
    let limit = if c.step == CastStep::TargetCount {
        subsets(later)
            .map(|(union, need)| union.or(*set).minus(taken).count(s).saturating_sub(need))
            .min()
            .unwrap_or(u64::MAX)
    } else {
        u64::MAX
    };
    let leaves = |choice: TargetSet<L>| hall(s, later, taken.or(choice));
    // An object takes one from each set it is in, where the other tokens of its stack stay.
    set.objects = set.objects.filter(|slot| {
        subsets(later).all(|(union, need)| {
            let left = union.minus(taken);
            let one = u64::from(left.objects.contains(slot));
            need == 0 || left.count(s) >= need + one
        })
    });
    set.players = set
        .players
        .filter(|player| leaves(TargetSet::of_players(PlayerSet::only(player))));
    let mut abilities = set.abilities;
    while abilities != 0 {
        let place = abilities.trailing_zeros();
        abilities &= !(1 << place);
        if !leaves(TargetSet::of_abilities(1 << place)) {
            set.abilities &= !(1 << place);
        }
    }
    limit
}

/// Whether the modes `picks` of `modal` can each be given targets that no other of them has
/// ([`vellum_card::ModeCount::distinct_targets`]).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn modes_fillable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &Modal,
    picks: ModePicks,
    you: Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
    words: Words,
) -> bool {
    let mut sets = [(TargetSet::<L>::empty(), 0); MOST_LINKED];
    let mut n = 0;
    for spec in modal
        .chosen(picks)
        .flat_map(|mode| mode.targets)
        .take(MOST_LINKED)
    {
        sets[n] = (
            candidates_through(s, t, spec, you, itself, x, source, words),
            u8::try_from(required(s, t, spec, itself, x)).unwrap_or(u8::MAX),
        );
        n += 1;
    }
    hall(s, &sets[..n], TargetSet::empty())
}

/// The modes of `legal` that may follow `picks` and still let each chosen mode have targets
/// of its own ([`vellum_card::ModeCount::distinct_targets`]).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn offers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &Modal,
    picks: ModePicks,
    legal: u8,
    player: crate::ids::Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
) -> u8 {
    let bounds = (modal.choose.min, modal.choose.max);
    crate::casting::modal::payable_modes(modal, picks, legal, bounds, |picks| {
        let words = super::printed_on(s, itself, source);
        Ok(modes_fillable(
            s, t, modal, picks, player, itself, x, source, words,
        ))
    })
    .unwrap_or_default()
}

/// Narrows `set`, the options of the spec at `spec` of a modal ability whose modes must have
/// different targets: not what another chosen mode targets, and only what leaves the later
/// modes something to target.
#[cold]
#[inline(never)]
pub(super) fn across_modes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &Modal,
    entry: &StackEntry<L>,
    spec: SpecIx,
    itself: Itself<L>,
    set: &mut TargetSet<L>,
) {
    let (taken, start, len) = other_modes(s, modal, entry, spec, usize::MAX);
    *set = set.minus(taken);
    let mut later = [(TargetSet::<L>::empty(), 0); MOST_LINKED];
    let specs = modal
        .chosen(s.entry_modes(entry))
        .flat_map(|mode| mode.targets)
        .skip(start + len);
    let mut n = 0;
    for spec in specs.take(MOST_LINKED) {
        later[n] = (
            entry_candidates(s, t, entry, spec, itself),
            required(s, t, spec, itself, entry.x.to_u64())
                .try_into()
                .unwrap_or(u8::MAX),
        );
        n += 1;
    }
    let later = &later[..n];
    let leaves = |choice: TargetSet<L>| hall(s, later, taken.or(choice));
    // An object takes one from each set it is in, where the other tokens of its stack stay.
    set.objects = set.objects.filter(|slot| {
        subsets(later).all(|(union, need)| {
            let left = union.minus(taken);
            let one = u64::from(left.objects.contains(slot));
            need == 0 || left.count(s) >= need + one
        })
    });
    set.players = set
        .players
        .filter(|player| leaves(TargetSet::of_players(PlayerSet::only(player))));
}

/// The targets chosen for the chosen modes of `modal` other than the one holding the spec at
/// `spec`, with that mode's first spec and number of specs among all the chosen modes' specs.
fn other_modes<L: Layout>(
    s: &State<L>,
    modal: &Modal,
    entry: &StackEntry<L>,
    spec: SpecIx,
    decided: usize,
) -> (TargetSet<L>, usize, usize) {
    let mut start = 0;
    let mut len = 0;
    for mode in modal.chosen(s.entry_modes(entry)) {
        len = mode.targets.len();
        if spec.index() < start + len {
            break;
        }
        start += len;
    }
    let mut taken = TargetSet::empty();
    for &target in entry.targets.iter().take(decided) {
        if !(start..start + len).contains(&target.spec().index()) {
            taken.add(target);
        }
    }
    (taken, start, len)
}

/// Targets already fixed before `decided` that must differ from the choice at `place`.
///
/// For one instance of "target", the same target can't be chosen twice (see CR 115.3).
/// "Another target" also excludes targets of linked specs and some modes require different
/// targets. Changing one target reserves every other target. Choosing new targets reserves
/// only the choices already made (see CR 115.7e).
#[cold]
#[inline(never)]
pub(super) fn fixed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    place: TargetPlace,
    decided: usize,
) -> TargetSet<L> {
    let spec = entry.targets.as_slice()[place.index()].spec();
    let mut taken = TargetSet::empty();
    if decided == 0 || entry.targets.len() <= 1 {
        return taken;
    }
    if let Some(modal) = entry
        .ability_in(t)
        .and_then(vellum_card::Ability::modes)
        .filter(|modal| modal.choose.distinct_targets)
    {
        taken = other_modes(s, modal, entry, spec, decided).0;
    }
    let group = group(s, t, entry, spec);
    for (other, target) in placed(entry.targets.as_slice()).take(decided) {
        if other == place {
            continue;
        }
        let at = target.spec().index();
        if target.spec() == spec
            || group.is_some_and(|(specs, start)| {
                (start..start + specs.len()).contains(&at)
                    && ((at < spec.index() && specs[spec.index() - start].distinct)
                        || (at > spec.index() && specs[at - start].distinct))
            })
        {
            taken.add(target);
        }
    }
    taken
}

impl<L: Layout> TargetSet<L> {
    pub(super) fn empty() -> Self {
        Self::of_objects(Bitboard::EMPTY)
    }

    pub(crate) fn is_empty(self) -> bool {
        self.objects.is_empty() && self.players.is_empty() && self.abilities == 0
    }

    pub(super) fn contains(self, target: Target<L>) -> bool {
        if let Some(r) = target.as_object() {
            self.objects.contains(r.slot)
        } else if let Some(player) = target.as_player() {
            self.players.contains(player)
        } else {
            matches!(target.as_ability(), Some(crate::state::AbilityTarget::At(place))
                if place < 64 && self.abilities & (1 << place) != 0)
        }
    }

    fn of_objects(objects: Bitboard<L::Slot>) -> Self {
        TargetSet {
            objects,
            players: PlayerSet::NOBODY,
            abilities: 0,
        }
    }

    fn of_players(players: PlayerSet) -> Self {
        TargetSet {
            players,
            ..Self::empty()
        }
    }

    fn of_abilities(abilities: u64) -> Self {
        TargetSet {
            abilities,
            ..Self::empty()
        }
    }

    /// Adds `target`, as [`TargetSet::remove`] takes it out.
    fn add(&mut self, target: Target<L>) {
        *self = self.or(
            match (target.as_object(), target.as_player(), target.as_ability()) {
                (Some(r), _, _) => Self::of_objects(Bitboard::single(r.slot)),
                (_, Some(player), _) => Self::of_players(PlayerSet::only(player)),
                (_, _, Some(crate::state::AbilityTarget::At(place))) if place < 64 => {
                    Self::of_abilities(1 << place)
                }
                _ => Self::empty(),
            },
        );
    }

    fn or(self, other: Self) -> Self {
        TargetSet {
            objects: self.objects | other.objects,
            players: self.players.union(other.players),
            abilities: self.abilities | other.abilities,
        }
    }

    pub(super) fn minus(self, other: Self) -> Self {
        TargetSet {
            objects: self.objects & !other.objects,
            players: self
                .players
                .filter(|player| !other.players.contains(player)),
            abilities: self.abilities & !other.abilities,
        }
    }
}
