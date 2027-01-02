//! Choosing targets (CR 601.2c), what the target being announced is chosen for, and whether
//! targets are still legal (CR 115.3, see CR 608.2b).
//!
//! Implements: CR 115.3, CR 115.5, CR 702.11b, CR 702.11d, CR 702.18

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Ability, Castings, FaceIx, TargetSpec, Words};
use crate::continuous::rule_change::Qualities;
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Small, index};
use crate::replacement::event::Sink;
use crate::state::{
    AbilityTarget, CastKind, CastStep, Casting, ObjectRef, StackEntry, StackItem, State, Target,
};
use crate::table::{Capability, GameTable};
use vellum_card::OpponentsChoice;
use vellum_kernel::Number as _;

pub(super) mod aimed;
mod amounts;
mod beside;
mod carried;
mod change;
pub(super) mod chooser;
pub(crate) mod chosen_type;
mod compared;
mod completion;
pub(super) mod costs;
pub(crate) mod different;
pub(super) mod distinct;
mod domain;
mod enough;
pub(super) mod evidence;
mod face_down;
pub(super) mod mode_chooser;
mod on_stack;
mod other;
pub(super) mod paid;
mod players;
mod protected;
pub(crate) mod random;
pub(super) mod required;
mod resolving;
pub(super) mod restricted;
mod takes;
pub(super) mod together;
mod unshared;
pub(super) mod x;

pub(crate) use change::{
    changed_targets, choose_new_at, have_a_single_target, new_targets, selectable_targets,
};
pub(super) use enough::enough_candidates;
use face_down::{face_down_targets, ordered_face_down_targets};
pub(crate) use on_stack::spells;
pub(crate) use players::player_matches;
pub(crate) use resolving::{still_legal, still_legal_for_spec};
pub(crate) use restricted::may_keep;
pub use takes::{target_takes, target_tone};

use carried::controlled_by_carried;
use compared::compared_with;
use domain::domain;
use on_stack::{abilities, ability_domain, aimed_abilities};
use protected::{player_targetable, targetable_objects, targetable_players, targeting};

use super::steps::{ability_event, advance, target_spec, top};

/// The objects, players and abilities on the stack a target spec can choose. A spec of most
/// kinds chooses only one of them, and the others are empty; "any target" chooses from
/// objects and players.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TargetSet<L: Layout = Small> {
    pub objects: Bitboard<L::Slot>,
    pub players: PlayerSet,
    /// The abilities, a bit for each place on the stack, counted from the bottom. A stack
    /// deeper than 64 entries needs the large layout, whose abilities above the 64th place
    /// are never candidates.
    pub abilities: u64,
}

/// The spell or ability whose targets are chosen or checked, which is an illegal target for
/// itself ([CR 115.5]): "A spell or ability on the stack is an illegal target for itself."
/// `spell` is the spell, if it is one; `on_stack` says whether its entry is the top of the
/// stack, as it is while its targets are chosen, where an ability target can name only the
/// entries below it. Before it is cast it is not yet on the stack, but it will have left the
/// zone it is in when its targets are chosen. During resolution its entry is held separately.
///
/// [CR 115.5]: https://yawgatog.com/resources/magic-rules/#R1155
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Itself<L: Layout = Small> {
    pub spell: Option<L::Slot>,
    on_stack: bool,
    preview: Option<SpellPreview>,
    /// The face a spell is or was cast as and the casting options it pays for, which a target it
    /// has only if a cost was paid asks for ([`TargetSpec::if_paid`]).
    cast: Option<(FaceIx, Castings)>,
    /// The place on the stack of an entry whose targets an effect changes (see CR 115.7),
    /// which, as an ability, can't be its own new target. A place past `u8::MAX` saturates,
    /// which is past every place an ability target can name.
    changing: Option<u8>,
    /// The player a triggered ability carries, or the defending player an activated ability
    /// keeps, whose permanents alone a spec for "that player
    /// controls" may choose ([`TargetSpec::that_player_controls`]).
    carried: Option<Seat>,
    /// The object a triggered ability triggered on, which a spec for "other than that creature"
    /// leaves out and one for "with lesser mana value" compares with.
    triggered_on: Option<ObjectRef<L>>,
    /// The object the cost of the spell or ability took, once it is paid, which a spec for
    /// "other than the creature tapped this way" leaves out.
    paid: Option<ObjectRef<L>>,
    /// What kind of spell or ability chooses or checks the targets.
    chooser: Chooser,
    /// Whether the permission a spell would be cast under has it cost more, which the right target
    /// may take off again ([`vellum_card::CastTerms::costs_more_unless`]). A spell on the stack
    /// remembers its increase itself.
    pub(super) increased: bool,
    /// Whether the spell is cast now only for a target that gives it flash
    /// ([`super::timing::needs_flash_target`]).
    flash_target: bool,
    /// The creature type a copied spell's targets must have, or one tried before a spell's caster
    /// chooses it, as a filter reads it ([`chosen_type`]). 0 for none: a spell on the stack
    /// remembers its own.
    chosen: u16,
    /// The X tried for a spell that has not announced it yet, which its mana value counts (see CR
    /// 202.3e), or the X of one that is resolving, whose entry the stack no longer holds. None for
    /// one whose entry is read: its X is 0 until it is announced.
    x: Option<L::Count>,
    /// The card that has the ability, for an ability on the stack: its target of "the chosen type"
    /// reads the choice made for that card's abilities, though its source has since become a copy
    /// ([`State::chosen_x_by`]). None for any other.
    holder: Option<L::Card>,
}

/// What chooses or checks targets, as a rule about spells and activated abilities tells them apart
/// ([`vellum_card::Governed::TargetWithSpellsOrActivated`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Chooser {
    SpellOrActivated,
    /// A triggered ability, or a copy of one.
    Triggered,
}

impl Chooser {
    fn of<L: Layout>(item: StackItem<L>) -> Self {
        match item {
            StackItem::Triggered { .. } => Self::Triggered,
            StackItem::Spell { .. } | StackItem::Activated { .. } => Self::SpellOrActivated,
        }
    }
}

/// The face elected before the card moves to the stack, or what marks a copy of a spell before
/// it has an object of its own: its colors, card types and subtypes, if they are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpellPreview {
    Cast(FaceIx),
    Copy(Option<Qualities>),
}

/// Nothing on the stack yet: an ability being activated, or a copy being made.
impl<L: Layout> Default for Itself<L> {
    fn default() -> Self {
        Itself {
            spell: None,
            on_stack: false,
            preview: None,
            cast: None,
            changing: None,
            carried: None,
            triggered_on: None,
            paid: None,
            chooser: Chooser::SpellOrActivated,
            increased: false,
            flash_target: false,
            chosen: 0,
            x: None,
            holder: None,
        }
    }
}

impl<L: Layout> Itself<L> {
    pub(super) fn casting(slot: L::Slot, face: FaceIx, costs: Castings) -> Self {
        Self {
            spell: Some(slot),
            preview: Some(SpellPreview::Cast(face)),
            cast: Some((face, costs)),
            ..Self::default()
        }
    }

    /// The same for a cast that `increase` more generic mana is asked for by the permission it is
    /// under: 0 for a cast that uses no lasting permission, as one offered while an effect resolves
    /// and one for a flashback cost are.
    pub(super) fn costing_more(self, increase: u8) -> Self {
        Self {
            increased: increase > 0,
            ..self
        }
    }

    /// The same for a cast that only the right target lets happen now, if `needed`.
    pub(super) fn for_flash(self, needed: bool) -> Self {
        Self {
            flash_target: needed,
            ..self
        }
    }

    /// The same with `x` tried as the X of a spell that has not announced it. One larger than a
    /// `Small` state holds reads as the largest it does, and can't be announced there.
    pub(super) fn announcing(self, x: u64) -> Self {
        let largest = || L::Count::try_from_u64(u8::MAX.into());
        Self {
            x: L::Count::try_from_u64(x).or_else(largest),
            ..self
        }
    }

    /// The options the spell is or would be cast with; none for an ability.
    fn costs(&self) -> Castings {
        self.cast.map_or(Castings::NONE, |(_, costs)| costs)
    }

    /// What `entry`, the top of the stack, chooses targets for.
    pub(super) fn top(entry: &StackEntry<L>) -> Itself<L> {
        Self::of_entry(entry, true)
    }

    /// What the resolving `entry` checks its targets for.
    fn resolving(entry: &StackEntry<L>) -> Itself<L> {
        Self::of_entry(entry, false)
    }

    /// What `entry` chooses or checks targets for: the spell, if it is one, and the player a
    /// triggered ability carries, read in one test of what the entry is.
    #[inline]
    fn of_entry(entry: &StackEntry<L>, on_stack: bool) -> Itself<L> {
        let (spell, cast, carried, triggered_on, paid) = match &entry.item {
            StackItem::Spell {
                object,
                face,
                costs,
                paid,
                ..
            } => (Some(object.slot), Some((*face, *costs)), None, None, *paid),
            StackItem::Triggered { info, .. } => {
                (None, None, Some(info.player()), info.object, None)
            }
            StackItem::Activated { of, paid, .. } => {
                (None, None, of.controller.defender(), None, *paid)
            }
        };
        Itself {
            spell,
            on_stack,
            preview: None,
            cast,
            changing: None,
            carried,
            triggered_on,
            paid,
            chooser: Chooser::of(entry.item),
            increased: false,
            flash_target: false,
            chosen: 0,
            x: (spell.is_some() && !on_stack).then_some(entry.x),
            holder: spell.is_none().then(|| entry.card()),
        }
    }

    /// The same, naming what the triggered ability in `entry` triggered on or carries, and the
    /// player it carries, and what its cost took: a copy of it compares with them too (see CR
    /// 707.10).
    pub(crate) fn naming_triggered_on(mut self, entry: &StackEntry<L>) -> Itself<L> {
        if self.triggered_on.is_none() {
            self.triggered_on = entry.info().and_then(|info| info.object);
        }
        if self.paid.is_none() {
            self.paid = Itself::of_entry(entry, false).paid;
        }
        if self.carried.is_none() {
            self.carried = entry.info().map(|info| info.player());
        }
        self.chooser = Chooser::of(entry.item);
        self
    }

    /// A copy of a spell or of an ability before it is on the stack: no candidate itself, and
    /// every entry on the stack is below it. `spell` says which it copies, and `qualities` are
    /// those of a copied spell, if they are read.
    pub(crate) fn copy(spell: bool, qualities: Option<Qualities>) -> Itself<L> {
        Itself {
            preview: spell.then_some(SpellPreview::Copy(qualities)),
            ..Itself::default()
        }
    }

    /// The same, whose targets must have the creature type `chosen` stands for
    /// ([`chosen_type::of_spell`]).
    pub(crate) fn choosing(self, chosen: u16) -> Itself<L> {
        Self { chosen, ..self }
    }

    /// Whether an ability chooses or checks these targets, not a spell or a copy of one.
    fn is_ability(&self) -> bool {
        self.spell.is_none() && !matches!(self.preview, Some(SpellPreview::Copy(_)))
    }

    /// `entry`, at `place` on the stack, whose targets a resolving effect changes: never its own
    /// target, while every other entry on the stack, the resolving spell included, may be one.
    pub(crate) fn changing(entry: &StackEntry<L>, place: usize) -> Itself<L> {
        Itself {
            changing: Some(u8::try_from(place).unwrap_or(u8::MAX)),
            ..Itself::resolving(entry)
        }
    }
}

/// The targets a spec can choose with the supplied word map. An ability's source, which
/// "another target" excludes, is the permanent with the ability.
#[allow(clippy::too_many_arguments)]
fn candidates_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    you: Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
    words: Words,
) -> TargetSet<L> {
    let TargetSet {
        objects,
        players,
        abilities,
    } = domain(s, t, spec, you, itself, source);
    TargetSet {
        objects: match compared_with(s, t, spec, you, x, source, &itself) {
            Some(x) if !objects.is_empty() => {
                let mut found =
                    objects.filter(|slot| spec.filter.matches_wide(s, t, slot, you, &words, x));
                if let Some(source) = says_other(s, spec, found, source)
                    && !other::source_passes(&spec.filter, &|part| {
                        part.matches_wide(s, t, source, you, &words, x)
                    })
                {
                    found.remove(source);
                }
                found
            }
            Some(_) | None => Bitboard::EMPTY,
        },
        players,
        abilities,
    }
}

/// The ability's source, if it is one of `objects` and the spec's filter says "other" of it in
/// one of its parts ([`other`]).
fn says_other<L: Layout>(
    s: &State<L>,
    spec: &TargetSpec,
    objects: Bitboard<L::Slot>,
    source: Option<ObjectRef<L>>,
) -> Option<L::Slot> {
    source
        .filter(|&source| objects.contains(source.slot) && s.is_current(source))
        .filter(|_| other::is_said(&spec.filter))
        .map(|source| source.slot)
}

/// The text changes of the object the target spec is printed on: the ability's source, or
/// the spell being cast, before it is on the stack too ([`State::words_as_spell`]).
pub(super) fn printed_on<L: Layout>(
    s: &State<L>,
    itself: Itself<L>,
    source: Option<ObjectRef<L>>,
) -> Words {
    if let Some(source) = source {
        return s.words_of(source.slot);
    }
    (itself.spell).map_or(Words::NONE, |slot| s.words_as_spell(slot))
}

impl<L: Layout> TargetSet<L> {
    pub(super) fn count(self, s: &State<L>) -> u64 {
        s.each_token(self.objects).count()
            + u64::from(self.players.count())
            + on_stack::count_abilities(s, self.abilities)
    }

    /// Takes out `target`, already chosen for the same instance of the word "target", which
    /// can't be chosen again ([CR 115.3]).
    ///
    /// [CR 115.3]: https://yawgatog.com/resources/magic-rules/#R1153
    fn remove(&mut self, target: Target<L>) {
        if let Some(r) = target.as_object() {
            self.objects.remove(r.slot);
        }
        if let Some(player) = target.as_player() {
            self.players.remove(player);
        }
        if let Some(AbilityTarget::At(place)) = target.as_ability() {
            self.abilities &= !(1 << place);
        }
    }
}

/// Whether every required target can be chosen
/// ([CR 115.3](https://yawgatog.com/resources/magic-rules/#R1153)): "The same target can't be
/// chosen multiple times for any one instance of the word "target" on a spell or ability."
pub(super) fn targetable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    ability: Option<&Ability>,
    you: Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
) -> bool {
    ability.is_none_or(|ability| match ability.targets_or_modes() {
        Ok(specs) => specs_fillable(s, t, specs, you, itself, x, source),
        Err(modal) => {
            debug_assert!(t.can(Capability::ModalSpells));
            super::modal::can_choose(s, t, modal, you, itself, x, source)
        }
    })
}

/// [`targetable`] for the target specs of one ability or mode.
pub(super) fn specs_fillable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    specs: &[TargetSpec],
    you: Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
) -> bool {
    specs.iter().all(|spec| {
        paid::required(s, t, spec, itself, x) == 0
            || enough_candidates(s, t, spec, you, itself, x, source, &|| {
                printed_on(s, itself, source)
            })
    }) && (specs.len() < 2
        || restricted::graveyards_hold(s, specs, x, &|spec| {
            let words = printed_on(s, itself, source);
            candidates_through(s, t, spec, you, itself, x, source, words)
        }))
        && distinct::linked(specs).is_none_or(|n| {
            let words = printed_on(s, itself, source);
            distinct::fillable(s, t, specs, n, you, itself, x, source, words)
        })
        && (!restricted::followed(specs)
            || restricted::pairable(s, t, specs, |spec| {
                let words = printed_on(s, itself, source);
                candidates_through(s, t, spec, you, itself, x, source, words)
            }))
}

/// Checks required targets with the word map of the spell or ability being offered.
#[allow(clippy::too_many_arguments)]
pub(super) fn targetable_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    ability: Option<&Ability>,
    you: Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
    words: impl Fn() -> Words,
) -> bool {
    ability.is_none_or(|a| {
        let specs = a.targets();
        specs.iter().all(|spec| {
            spec.required_at(x) == 0
                || enough_candidates(s, t, spec, you, itself, x, source, &words)
        }) && (specs.len() < 2
            || restricted::graveyards_hold(s, specs, x, &|spec| {
                candidates_through(s, t, spec, you, itself, x, source, words())
            }))
            && distinct::linked(specs)
                .is_none_or(|n| distinct::fillable(s, t, specs, n, you, itself, x, source, words()))
            && (!restricted::followed(specs)
                || restricted::pairable(s, t, specs, |spec| {
                    candidates_through(s, t, spec, you, itself, x, source, words())
                }))
    })
}

/// The slot of an entry's ability source; a spell has none.
pub(super) fn source_of<L: Layout>(entry: &StackEntry<L>) -> Option<L::Slot> {
    entry.source().map(|r| r.slot)
}

/// Chooses the targets of the triggered ability just put on the stack, if it has any.
///
/// See [CR 603.3d](https://yawgatog.com/resources/magic-rules/#R6033d): "The remainder of the
/// process for putting a triggered ability on the stack is identical to the process for
/// casting a spell listed in rules 601.2c-d. If a choice is required when the triggered
/// ability goes on the stack but no legal choices can be made for it, ... the ability is
/// simply removed from the stack."
pub(crate) fn target_trigger<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let entry = top(s);
    let Some(ability) = entry.ability_in(t) else {
        return Ok(());
    };
    if let Some(modal) = ability.modes() {
        // Its modes are chosen before their targets (see CR 700.2b).
        let Some(step) = super::modal::of_trigger(s, t, sink, modal)? else {
            remove_unannounced(s, sink);
            return Ok(());
        };
        let c = Casting::new(top(s).controller(), CastKind::Trigger, step);
        return advance(s, t, sink, c);
    }
    if ability.targets().is_empty() {
        // The trigger is already on the stack, with no choices to announce first
        // (see [CR 603.3](https://yawgatog.com/resources/magic-rules/#R6033)):
        // "its controller puts it on the stack as an object that's not a card".
        sink.note(ability_event(entry));
        sink.read_through(|| s.entry_words(entry));
        return Ok(());
    }
    if !targetable_through(
        s,
        t,
        Some(ability),
        entry.controller(),
        Itself::top(entry),
        vellum_kernel::UnsignedNumber::to_u64(entry.x),
        entry.source(),
        || s.entry_words(entry),
    ) {
        remove_unannounced(s, sink);
        return Ok(());
    }
    let chooser = carried::target_chooser(s, entry, ability.targets());
    let c = Casting::new(chooser, CastKind::Trigger, CastStep::TargetCount);
    advance(s, t, sink, c)
}

/// Removes from the stack the triggered ability on top of it, for which no legal mode or target
/// was chosen as it was put there (see CR 603.3c and see CR 603.3d). An ability that triggered as
/// it did names nothing from then on, and not the next ability put in its place.
#[cold]
pub(super) fn remove_unannounced<L: Layout>(s: &mut State<L>, sink: &mut Sink<L>) {
    s.take_top_of_stack();
    s.repair_stack_entries(s.stack().len(), false);
    s.settle_captured_words();
    sink.departed(|| s.stack().len());
}

/// The targets a stack entry can choose through its captured wording.
fn entry_candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    itself: Itself<L>,
) -> TargetSet<L> {
    candidates_through(
        s,
        t,
        spec,
        entry.controller(),
        itself,
        vellum_kernel::UnsignedNumber::to_u64(entry.x),
        entry.source(),
        s.entry_words(entry),
    )
}

/// The objects or players the current target spec can still choose: not one already chosen
/// for it, and for a spec linked to others by "another target", what [`distinct::announce`]
/// leaves.
pub(super) fn target_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> TargetSet<L> {
    options_with_limit(s, t, c).0
}

/// The choices and the limit an "another target" clause puts on their number.
pub(super) fn options_with_limit<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> (TargetSet<L>, u64) {
    let (mut set, limit) = legal_with_limit(s, t, c);
    let entry = top(s);
    // The caster pays, whoever chooses the target.
    let payer = Casting {
        player: entry.controller(),
        ..*c
    };
    if costs::may_filter(t) {
        // A table too small to try a choice offers the targets as they are.
        costs::affordable(s, t, &payer, entry, &mut set).unwrap_or_default();
    }
    if costs::priced(t) {
        evidence::affordable(s, t, &payer, entry, &mut set).unwrap_or_default();
    }
    (set, limit)
}

/// [`options_with_limit`] with the targets whose cost the caster could not pay among them.
fn legal_with_limit<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> (TargetSet<L>, u64) {
    let entry = top(s);
    // The spec, and whether a later spec of its ability is "another target", from one lookup
    // of the ability's specs. A modal spell's spec, or a spliced card's, is found apart.
    let own = match entry.ability_in(t).map(Ability::targets_or_modes) {
        Some(Ok(specs)) => specs.get(c.spec.index()).map(|spec| {
            let later = distinct::linked(specs).is_some_and(|n| c.spec.index() + 1 < n);
            (spec, later, specs)
        }),
        Some(Err(_)) | None => None,
    };
    let of_mode = own.is_none();
    let (spec, later, specs) = own.unwrap_or_else(|| {
        let spec = target_spec(s, t, entry, c.spec).expect("the pending target spec");
        (spec, distinct::later(s, t, entry, c.spec), &[])
    });
    let itself = Itself::top(entry).for_flash(protected::announces_for_flash(s, t, c, entry));
    let mut set = entry_candidates(s, t, entry, spec, itself);
    for &target in entry.targets.iter().filter(|x| x.spec() == c.spec) {
        set.remove(target);
    }
    let mut limit = u64::MAX;
    if spec.distinct || later {
        limit = distinct::announce(s, t, entry, c, itself, &mut set);
    }
    if let Some(Ok(specs)) = entry.ability_in(t).map(Ability::targets_or_modes)
        && (spec.distinct || later || restricted::followed(specs))
    {
        let candidates = |spec: &TargetSpec| entry_candidates(s, t, entry, spec, itself);
        restricted::narrow_shared(s, t, specs, c.spec.index(), candidates, &mut set);
    }
    // A player is offered only while their graveyard holds the cards a later spec requires.
    if !set.players.is_empty() {
        let (group, start) = if of_mode {
            distinct::group(s, t, entry, c.spec)
                .or_else(|| {
                    t.can(Capability::Splice)
                        .then(|| super::splice::target_group(s, t, entry, c.spec))
                        .flatten()
                })
                .unwrap_or((&[], 0))
        } else {
            (specs, 0)
        };
        if group.len() > 1 {
            let x = vellum_kernel::UnsignedNumber::to_u64(entry.x);
            let candidates = |spec: &TargetSpec| entry_candidates(s, t, entry, spec, itself);
            restricted::narrow_graveyards(
                s,
                group,
                c.spec.index() - start,
                x,
                &candidates,
                &mut set,
            );
        }
    }
    if of_mode
        && let Some(modal) = entry
            .ability_in(t)
            .and_then(Ability::modes)
            .filter(|modal| modal.choose.distinct_targets)
    {
        distinct::across_modes(s, t, modal, entry, c.spec, itself, &mut set);
    }
    if together::compared(spec) {
        together::announce(s, t, c, entry, spec, &mut set);
    }
    // No more targets are asked for than have one value.
    if let Some(stat) = spec.same_value
        && c.step == CastStep::TargetCount
    {
        limit = limit.min(together::most_equal(s, t, stat, set.objects));
    }
    if let Some(quality) = spec.different {
        different::narrow(s, t, entry, c.spec, None, quality, &mut set);
    }
    if restricted::restricts(spec) {
        let left = if let CastStep::Target { left } = c.step {
            left
        } else {
            0
        };
        restricted::narrow(s, t, entry, spec, c.spec, None, 0, left, &mut set);
    }
    if spec.chosen_by_opponent == Some(OpponentsChoice::TheyControl) {
        chooser::narrow(s, c.player, entry.controller(), &mut set);
    }
    (set, limit)
}

pub(super) fn target_candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Candidates<L>, Full> {
    let mut set = target_options(s, t, c);
    if required::possible(t) {
        required::narrow(s, t, c, &mut set)?;
    }
    let TargetSet {
        objects,
        players,
        abilities,
    } = set;
    let down = face_down_targets(s, t, objects);
    if players.is_empty() && abilities == 0 && down.is_empty() {
        return Ok(Candidates::Objects(collapse(s, objects)));
    }
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for player in players.in_seat_order() {
        list.push(Opt::Player(player))?;
    }
    // Abilities on the stack, the top first, as the stack is read.
    let mut unlisted = abilities;
    while unlisted != 0 {
        let place = usize::try_from(unlisted.ilog2()).expect("a bit in a u64");
        unlisted &= !(1 << place);
        list.push(Opt::Ability(index::<L>(place)))?;
    }
    Candidates::<L>::extend_options(&mut list, collapse(s, objects & !down), |out, slot| {
        out.push(Opt::Object(slot))
    })?;
    if !down.is_empty() {
        ordered_face_down_targets(s, down, &mut list)?;
    }
    Ok(Candidates::Options(list))
}
