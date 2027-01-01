//! Derived characteristics: continuous effects applied in layers, recomputed from base when
//! dirty (see CR 613).
//!
//! Implements: CR 611.3, CR 613.1, CR 613.2a, CR 613.3, CR 613.6

mod apply;
mod applying;
mod color_definitions;
mod copied;
mod dependency;
mod emblems;
pub mod entering;
mod entry_copies;
mod exchanged_text;
mod forbidden;
mod full_text;
mod granted;
mod graveyards;
pub mod inspect;
mod key;
mod lingering;
mod merged;
mod other_zones;
mod own_toughness;
mod player_rules;
mod stored;
mod text;
mod together;
mod words_of_all;

pub(super) use apply::{asked_of, printed_keywords};
use applying::Applying;
use inspect::{Stage, Trace};
use key::{Apply, Target};
use text::reader;

pub(crate) use entering::{entered, lost_entering};
pub(crate) use entry_copies::copies_choice;
pub(crate) use forbidden::lost_grant;
pub(super) use forbidden::start_allowed;
pub(crate) use full_text::as_it_enters;
pub(crate) use player_rules::{
    controlling_more, controlling_most, listening, rule_of_permanent_applies,
};
pub(crate) use together::order_may_matter;

use vellum_kernel::derive::{ManaChanges, Rederive};

use crate::bitboard::Bitboard;
use crate::card::{AbilityIx, FaceIx, Layer, Words};
use crate::decision::{Outcome, StallReason};
use crate::fixed::Full;
use crate::layout::{Layout, Queue, index};
use crate::replacement::event::{Listens, ReplacementKind, Replaces, Sink};
use crate::state::{Flag, GrantSource, LayerChange, Rules, State};
use crate::static_ability::Inputs;
use crate::table::{Capability, FaceFacts, GameTable};
use granted::{
    GRANTED, Granted, GrantedTo, PASSES, granted_layer_effects, slice, static_ability_of,
};

pub(crate) use apply::filter_reads;

/// What a static ability with parts in several layers did where it began: the permanents
/// it applies to, or none if it did not begin, its permanent having lost the ability by the
/// time its first layer came ([CR 613.6]): "If an effect starts to apply in one layer and/or
/// sublayer, it will continue to be applied to the same set of objects in each other applicable layer
/// and/or sublayer, even if the ability generating the effect is removed during this
/// process." The later parts read it.
///
/// [CR 613.6]: https://yawgatog.com/resources/magic-rules/#R6136
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct Begun<L: Layout> {
    /// The battlefield position of the permanent with the ability.
    from: u16,
    /// The ability's index on that permanent's face.
    order: u8,
    grant_source: Option<GrantSource<L>>,
    members: Option<Bitboard<L::Slot>>,
}

/// Recomputes `derived` if anything changed since the last recompute. Every chokepoint that
/// mutates a layer input sets `derived_dirty`, and every path that reads `derived` after one
/// calls this first, so reads never see stale values and never recompute.
///
/// [`Full`] if an effect that applies had no place in the list of them: the results are
/// stored without it, so nothing reads a stale one before the caller stalls the game, as it
/// must.
pub fn refresh<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<(), Full> {
    if s.is_derived_stale() {
        return refresh_stale(s, t, sink);
    }
    Ok(())
}

/// Refreshes the layers after the caller has checked that the results are stale.
#[inline]
pub(crate) fn refresh_stale<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    debug_assert!(s.is_derived_stale());
    sink.work.layer_recomputes += 1;
    if t.can_either(Capability::CopiesEntryChoice, Capability::ChangesWordsOfAll) {
        let settled = settle_kept(s, t);
        let recomputed = recompute(s, t, &mut sink.work.dependency_trials, &mut ());
        if t.can(Capability::TakesFullText) {
            let texts = full_text::settle(s, t, &mut |s| {
                let settled = settle_kept(s, t);
                settled.and(recompute(s, t, &mut sink.work.dependency_trials, &mut ()))
            });
            return settled.and(recomputed).and(texts);
        }
        return settled.and(recomputed);
    }
    recompute(s, t, &mut sink.work.dependency_trials, &mut ())
}

/// Makes the entries of the Effects store that static abilities keep there be those that apply now:
/// the copies ([`entry_copies`]), then the text changes that the copied faces make
/// ([`words_of_all`]).
#[cold]
#[inline(never)]
fn settle_kept<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    if t.can(Capability::CopiesEntryChoice) {
        entry_copies::settle(s, t)?;
    }
    if t.can(Capability::ChangesWordsOfAll) {
        words_of_all::settle(s, t)?;
    }
    Ok(())
}

/// [`refresh`], for a tool that changed a state through the board door
/// ([`State::board`]) and reads it next: a tool that takes a card out of a position and
/// wants the cost of the recompute left out of what it counts after.
/// [`Full`] as [`refresh`] gives it.
pub fn rederive<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    refresh(s, t, &mut Sink::default())
}

/// [`refresh`] for what the engine's loop reads next, and the game's outcome if it is over.
/// A finished game is refreshed too: its final view reads the layer results, which the
/// damage or loss of life that ended it may have left stale. A recompute with no room for an
/// effect ends the game stalled, as any capacity that runs out does, so the game is then
/// over.
pub(crate) fn over_or_refreshed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Option<Outcome> {
    if refresh(s, t, sink).is_err() && s.outcome().is_none() {
        s.end_game(Outcome::Stalled(StallReason::Capacity));
    }
    s.outcome()
}

/// Recomputes every permanent's characteristics from base ([CR 613.1]): "The values of an object's
/// characteristics are determined by starting with the actual object. For a card, that means the
/// values of the characteristics printed on that card. For a token or a copy of a spell or card,
/// that means the values of the characteristics defined by the effect that created it. Then all
/// applicable continuous effects are applied in a series of layers in the following order".
///
/// Within a layer, effects apply in timestamp order (see [CR 613.7]): "An effect with an earlier
/// timestamp is applied before an effect with a later timestamp." Effects from
/// characteristic-defining abilities come first (CR 613.3), in their own group in
/// layer 5 or in layer 7a. An effect that depends on another in its layer waits for it
/// (see [CR 613.8], [`dependency`]).
///
/// The layers apply one at a time: every effect of a layer is applied to every permanent
/// before any effect of the next. A static ability whose set is chosen by a filter, or whose
/// "as long as" reads characteristics, finds them as its layer comes up, against what the
/// layers before it made of each permanent ([`apply::static_members`]).
///
/// The kernel has ended the effects on objects that left their zone as they left, and stores
/// the results, with what each face-down permanent's controller now sees, as the
/// recompute finishes ([`vellum_kernel::derive::Rederive::finish`]), and with them the rules
/// the permanents' static abilities change for each player ([`player_rules`]).
///
/// In a game where a card grants a static ability with a continuous effect, the layers run
/// again while a run finds such abilities granted that it did not apply, at most three times
/// ([`granted`]).
///
/// [`Full`] if the list of effects had no place for one: the results are stored all the
/// same, lacking that effect, for a caller that ends the game.
///
/// [CR 613.1]: https://yawgatog.com/resources/magic-rules/#R6131
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
/// [CR 613.8]: https://yawgatog.com/resources/magic-rules/#R6138
//
// Never inlined: [`refresh`] is called far more often than the results are stale, and inlined
// there the recompute's saving and restoring of registers runs on every call (1.6% of the
// count gate's instructions when it was).
#[inline(never)]
fn recompute<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trials: &mut u64,
    trace: &mut impl Trace<L>,
) -> Result<(), Full> {
    let Some(mut s) = s.rederive() else {
        return Ok(());
    };
    let mut granted: Granted<L> = None;
    let mut granted_inputs = Inputs::NONE;
    let mut passes = 1;
    let (listed, applied) = loop {
        let (listed, applied) = apply_layers(&mut s, t, granted.as_ref(), trials, trace);
        if passes == PASSES || !t.can(Capability::GrantsLayerEffect) {
            break (listed, applied);
        }
        match granted_layer_effects(&s, t) {
            Ok(found) if slice::<L>(found.as_ref()) != slice::<L>(granted.as_ref()) => {
                // Every run's abilities count, those a later run no longer finds too: what
                // they read decided what that run found.
                if t.can(Capability::LayerInputs) {
                    granted_inputs = granted::inputs(t, slice::<L>(found.as_ref()), granted_inputs);
                }
                granted = found;
            }
            Ok(_) => break (listed, applied),
            Err(full) => break (listed.and(Err(full)), applied),
        }
        passes += 1;
    };
    let Applied {
        removed,
        printed_mana_changed,
        protection,
        listening,
        replacing,
        rule_makers,
        rules_for_all,
        face_down,
    } = applied;
    let ((listening, mut replacing), mut rules) = if removed {
        player_rules::listening_and_rules(&s, t)
    } else {
        ((listening, replacing), {
            let mut rules = player_rules::of_makers(&s, t, rule_makers);
            for p in s.seated().in_seat_order() {
                rules[p.index()] = rules[p.index()].union(rules_for_all);
            }
            rules
        })
    };
    if t.can(Capability::GrantsPlayerRule) {
        player_rules::add_granted(&s, t, &mut rules);
    }
    if protection {
        replacing |= Replaces::PROTECTION;
    }
    if t.can_any(granted::GRANTS_REPLACEMENTS) {
        replacing |= granted::replacing(&s, t);
    }
    if t.can(Capability::EmblemLimitsDamage) && emblems::limit_damage(&s, t) {
        replacing |= Replaces::kind(ReplacementKind::Damage);
    }
    // What the static abilities read that no layer writes, so that a mutator of one of
    // them marks the results stale: in a game with no card that reads any, nothing. A
    // permanent that lost its abilities keeps its inputs, which costs a recompute too many
    // while it stays so and saves reading the results.
    let inputs = if t.can(Capability::LayerInputs) {
        let off_faces = if t.can(Capability::KeywordCounters) {
            granted_inputs.union(Inputs::COUNTERS)
        } else {
            granted_inputs
        };
        // The text a permanent has from a graveyard's top card doesn't say that it came from there.
        let off_faces = if t.can(Capability::TakesFullText) {
            off_faces.union(Inputs::GRAVEYARDS)
        } else {
            off_faces
        };
        let off_faces = graveyards::with_inputs(&s, t, off_faces);
        let merges = t.can(Capability::Merges);
        s.battlefield().iter().fold(off_faces, |inputs, &slot| {
            let inputs = inputs.union(s.definition(slot).layer_inputs(t));
            if merges {
                merged::inputs(&s, t, slot, inputs)
            } else {
                inputs
            }
        })
    } else {
        Inputs::NONE
    };
    let grants_mana = t.can(Capability::GrantsMana);
    let granted_mana = grants_mana && s.summarize_granted_mana(t);
    let lent_land_mana = granted_mana && s.lend_land_mana(t);
    let mana_changed = ManaChanges::new(printed_mana_changed || lent_land_mana, granted_mana);
    s.finish(
        (listening, replacing),
        rules,
        inputs,
        removed,
        mana_changed,
        face_down,
    );
    listed
}

/// What kinds of effect one run of the layers applied, which the results stored with the
/// layer results are read from.
#[derive(Clone, Copy)]
struct Applied<L: Layout> {
    /// An effect that removes abilities.
    removed: bool,
    /// A change to land types or printed abilities that can change a permanent's mana
    /// ([`State::makes_card_mana`]).
    printed_mana_changed: bool,
    /// An effect that gives protection ([`Replaces::PROTECTION`]).
    protection: bool,
    /// Event masks read from the base faces, usable while no effect removed abilities.
    listening: Listens,
    replacing: Replaces,
    /// The permanents that may make player rules. Their controller and conditions are read
    /// once the layers settle.
    rule_makers: Bitboard<L::Slot>,
    /// Unconditional rules for all players from ordinary faces.
    rules_for_all: Rules,
    face_down: Bitboard<L::Slot>,
}

/// One run of the layers over every permanent, from its copiable values to layer 7d, with
/// the static abilities of `granted` listed with those of the permanents' faces. Returns
/// [`Full`] if the list had no place for an effect, and what kinds of effect applied.
#[allow(
    clippy::disallowed_methods,
    reason = "the layers read a permanent's printed face up, by each ability's place on it"
)]
fn apply_layers<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    granted: Option<&<L as Layout>::Queue<GrantedTo<L>, 8>>,
    trials: &mut u64,
    trace: &mut impl Trace<L>,
) -> (Result<(), Full>, Applied<L>) {
    // Made at the first effect that applies: most recomputes have none, and the list is big.
    let mut list: Option<Applying<L>> = None;
    let mut listed = Ok(());
    let mut merged = false;
    let mut omitted = false;
    let mut withheld = false;
    let mut withheld_mana = false;
    let mut listening = Listens::NONE;
    let mut replacing = Replaces::NONE;
    let mut rule_makers = Bitboard::EMPTY;
    let mut rules_for_all = Rules::NONE;
    let mut face_down = Bitboard::EMPTY;
    let mut has_pt_counters =
        s.other_pt_counters().next().is_some() || t.can(Capability::HoneCounters);
    let can_merge_permanents = t.can(Capability::Merges);
    // The rows of the table of grants are written again as the changes that grant apply.
    s.clear_grants();
    let mut start = 0;
    // Layer 1 starts from the copiable values (CR 613.2a). Copy exceptions and
    // the effects that need listing are handled in battlefield order.
    while let Some(i) = s.initialize_printed_until(t, start, |slot, object, front| {
        listening |= front.listening;
        replacing |= front.replacing;
        rules_for_all = rules_for_all.union(front.rules_for_all);
        if front.deferred_rules {
            rule_makers.insert(slot);
        }
        let counters = object.counters();
        has_pt_counters |= counters.plus_one != counters.minus_one;
    }) {
        start = i + 1;
        let slot = s.battlefield()[i];
        let object = s.object(slot);
        let copy = object.flags().has(Flag::Copy);
        let counters = object.counters();
        has_pt_counters |= counters.plus_one != counters.minus_one;
        if object.face().is_face_down() {
            face_down.insert(slot);
        }
        let what = s.definition(slot);
        let masks = (what.may_listen(t), what.may_replace(t));
        let (listens, replaces) = if can_merge_permanents && copy {
            merged::masks(s, t, slot, masks)
        } else {
            masks
        };
        listening |= listens;
        replacing |= replaces;
        let facts = if copy { None } else { what.printed_facts(t) };
        if replaces.changes_player_rules() {
            // Debug builds record each rule ability when it takes effect.
            if !cfg!(debug_assertions) && facts.is_some_and(FaceFacts::unconditional_rules_for_all)
            {
                rules_for_all = rules_for_all.union(what.player_rules(t));
            } else {
                rule_makers.insert(slot);
            }
        }
        if copy {
            let (omits_ability, is_merged, full) = copied::list(s, t, &mut list, i);
            omitted |= omits_ability;
            merged |= is_merged;
            listed = listed.and(full);
            continue;
        }
        if !facts.is_some_and(FaceFacts::has_layer_effect) {
            continue;
        }
        let f = what.face(t);
        let (source, face) = what.record(t);
        for (ability, n) in f.abilities.iter().zip(0..) {
            let Some(spec) = ability.layer() else {
                continue;
            };
            let on = Listed {
                at: i,
                order: n,
                source,
                face,
                grant_source: None,
            };
            listed = listed.and(list_static(s, t, &mut list, on, ability, spec));
        }
    }
    trace.record(s, Stage::Base);
    let mut exchanged = false;
    if s.changes_text() && can_merge_permanents {
        let full;
        (exchanged, full) = exchanged_text::list(s, t, &mut list);
        listed = listed.and(full);
    }
    listed = listed.and(list_off_faces(s, t, &mut list, granted));
    if t.can(Capability::DesignatedAbilities) {
        match crate::objects::designation::withhold(s, t) {
            Ok((missing, mana)) => {
                withheld = missing;
                withheld_mana = mana;
            }
            Err(full) => listed = Err(full),
        }
        trace.record(s, Stage::Designation);
    }
    // Layer 3 for the type lines, after every permanent's layer 1 values: nothing listed
    // above reads them (`apply::holds_from_base`).
    let text = if s.changes_text() {
        let (text, full) = text::type_lines(s, t);
        if exchanged {
            exchanged_text::define_types(s, t);
        }
        trace.record(s, Stage::Text);
        listed = listed.and(full);
        text
    } else {
        text::Changed::default()
    };
    listed = listed.and(stored::list(s, t, &mut list));
    let mut applied = Applied {
        removed: text.removed || omitted || withheld || exchanged,
        printed_mana_changed: text.land_types
            || text.removed
            || omitted
            || merged
            || withheld_mana
            || exchanged,
        protection: false,
        listening,
        replacing,
        rule_makers,
        rules_for_all,
        face_down,
    };
    if let Some(list) = &mut list {
        list.as_mut_slice().sort_unstable_by_key(Apply::key);
        // Before any applies: a power counted from cards in exile (layer 7a) reads their
        // colors as the effects that reach there leave them (layer 5).
        listed = listed.and(other_zones::reach(s, t, list.as_slice()));
        // The counters of layer 7c apply after its effects and before those of 7d.
        let split = (list.as_slice()).partition_point(|a| a.layer <= Layer::PtModifying);
        let (to_7c, after) = list.as_slice().split_at(split);
        let mut begun = None;
        // "Each creature you control with a mana ability gets +2/+2" asks what layer 6 made of each.
        let (settled, to_7c) = if t.can(Capability::LayersReadManaAbilities) {
            let split = to_7c.partition_point(|a| a.layer <= Layer::Ability);
            let (before, from_7a) = to_7c.split_at(split);
            let applied = apply_in_order(s, t, before, &mut begun, trials, trace);
            s.settle_abilities(t);
            (applied, from_7a)
        } else {
            (Ok(()), to_7c)
        };
        let own_toughness = t.can(Capability::LayersReadToughness);
        let first = if own_toughness {
            own_toughness::before_counters(s, t, to_7c, &mut begun, trials, trace)
        } else if t.can(Capability::ReadsBasePower) {
            apply_keeping_base_powers(s, t, to_7c, &mut begun, trials, trace)
        } else {
            apply_in_order(s, t, to_7c, &mut begun, trials, trace)
        };
        let counters_res = apply::counters(s, t);
        trace.record(s, Stage::Counters);
        let waited = if own_toughness {
            own_toughness::after_counters(s, t, to_7c, &mut begun, trace)
        } else {
            Ok(())
        };
        let second = apply_in_order(s, t, after, &mut begun, trials, trace);
        if t.can(Capability::LayersReadManaAbilities) {
            s.resume();
        }
        listed = listed
            .and(settled)
            .and(first)
            .and(counters_res)
            .and(waited)
            .and(second);
        for a in list.iter() {
            let removes_abilities = a.change.removes_abilities();
            applied.removed |= removes_abilities;
            applied.printed_mana_changed |= removes_abilities
                || matches!(
                    a.change,
                    LayerChange::AddSubtype(_)
                        | LayerChange::AddEveryBasicLandType
                        | LayerChange::AddEveryLandType
                        | LayerChange::LoseLandTypes
                );
            applied.protection |= matches!(
                a.change,
                LayerChange::AddProtection(_)
                    | LayerChange::Protect { .. }
                    | LayerChange::ProtectChosen { .. }
            ) || apply::borrows_protection(t, a.source, a.change).is_some()
                || apply::borrows_colors(t, a.source, a.change).is_some();
        }
    } else {
        listed = listed.and(other_zones::reach(s, t, &[]));
        if t.can(Capability::ReadsBasePower) {
            s.keep_base_powers();
        }
        if has_pt_counters {
            listed = listed.and(apply::counters(s, t));
            trace.record(s, Stage::Counters);
        }
    }
    (listed, applied)
}

/// Lists the effects that come from no ability printed on a permanent's face: the
/// characteristic-defining colors of copies, the static abilities of the players' emblems and
/// of cards in graveyards and of spells on the stack, the effects that outlived their permanents,
/// and the static abilities of `granted`. [`Full`] if the list had no place for one.
#[inline]
fn list_off_faces<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    list: &mut Option<Applying<L>>,
    granted: Option<&<L as Layout>::Queue<GrantedTo<L>, 8>>,
) -> Result<(), Full> {
    let mut listed = Ok(());
    if t.can(Capability::DefinesColor) {
        listed = listed.and(color_definitions::list(s, t, list));
    }
    if t.can(Capability::EmblemStatics) {
        listed = listed.and(emblems::list(s, t, list));
    }
    if t.can(Capability::GraveyardStatics) {
        listed = listed.and(graveyards::list(s, t, list));
    }
    if t.can(Capability::SpellStatics) {
        listed = listed.and(graveyards::list_spells(s, t, list));
    }
    if t.can(Capability::Lingers) {
        listed = listed.and(lingering::list(s, t, list));
    }
    if let Some(granted) = granted {
        listed = listed.and(granted::list_static_effects(s, list, t, granted));
    }
    listed
}

/// Where a static ability being listed is: the battlefield position of its permanent, its
/// [`Apply::order`], and the card and face it is printed on.
#[derive(Clone, Copy)]
struct Listed<L: Layout> {
    at: usize,
    order: u8,
    source: L::Card,
    face: FaceIx,
    grant_source: Option<GrantSource<L>>,
}

mod listing;
use listing::list_static;

/// Applies `list`, effects sorted by layer and timestamp: all of a layer's before any of the
/// next one's, so each layer applies to what the layers before it made of every permanent,
/// and an effect that finds what it applies to as it applies sees those results.
///
/// Within a layer, effects apply in timestamp order unless one depends on another
/// ([`dependency`]). A static ability begins in its first layer if its permanent still has
/// it as the ability comes up ([`Begun`]). One whose effect has parts in later layers
/// carries the set it found to them in `begun`.
///
/// [`Full`] if an ability's set had no place in `begun`, or a removal of abilities no place
/// in a permanent's mask ([`apply::apply`]): the rest still applies, for a caller that
/// stalls the game.
///
/// Out of line: most recomputes apply nothing, and the rest of the recompute runs for every
/// one.
#[inline(never)]
fn apply_in_order<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    list: &[Apply<L>],
    begun: &mut Option<L::Queue<Begun<L>, 32>>,
    trials: &mut u64,
    trace: &mut impl Trace<L>,
) -> Result<(), Full> {
    let mut applied = Ok(());
    let mut head = 0;
    while head < list.len() {
        let layer = list[head].layer;
        let end = head + list[head..].partition_point(|a| a.layer == layer);
        let segment = &list[head..end];
        if segment.len() > 1 && dependency::may_depend(s, t, segment) {
            applied = applied.and(dependency::apply_ordered(
                s, t, segment, begun, trials, trace,
            ));
        } else {
            for a in segment {
                applied = applied.and(apply_one(s, t, a, begun, trace));
            }
        }
        head = end;
    }
    applied
}

/// [`apply_in_order`] for `to_7c`, the effects of every layer up to 7c, in a game with a card that
/// reads a base power: each permanent's is its power once the effects of layers 7a and 7b have
/// applied (see [CR 613.4b]): "Effects that set power and/or toughness to a specific number or
/// value are applied. Effects that refer to the base power and/or toughness of a creature apply in
/// this layer."
///
/// [CR 613.4b]: https://yawgatog.com/resources/magic-rules/#R6134b
#[cold]
#[inline(never)]
fn apply_keeping_base_powers<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    to_7c: &[Apply<L>],
    begun: &mut Option<L::Queue<Begun<L>, 32>>,
    trials: &mut u64,
    trace: &mut impl Trace<L>,
) -> Result<(), Full> {
    let split = to_7c.partition_point(|a| a.layer <= Layer::PtSetting);
    let (setting, modifying) = to_7c.split_at(split);
    let set = apply_in_order(s, t, setting, begun, trials, trace);
    s.keep_base_powers();
    set.and(apply_in_order(s, t, modifying, begun, trials, trace))
}

/// Applies one effect of [`apply_in_order`]: finds what it applies to now
/// ([`members`]) and changes each. The first part of a static ability with more parts
/// records the set it began on, or that it did not begin, for the later parts.
fn apply_one<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    a: &Apply<L>,
    begun: &mut Option<L::Queue<Begun<L>, 32>>,
    trace: &mut impl Trace<L>,
) -> Result<(), Full> {
    let members = members(s, t, a, begun.as_ref());
    let mut applied = Ok(());
    let from = match (a.from, a.target) {
        (Some((from, true)), _) => Some(from.into()),
        (None, Target::Lingering { at, begins, .. }) if begins => Some(lingering::begun_from(at)),
        _ => None,
    };
    if let Some(from) = from
        && a.parts > 1
    {
        let carried = Begun {
            from,
            order: a.order,
            grant_source: a.grant_source,
            members,
        };
        applied = begun.get_or_insert_with(Default::default).push(carried);
    }
    let Some(members) = members else {
        return applied;
    };
    trace.selected(a.change, members);
    let by = reader(s, a);
    let result = applied.and(apply::apply_to_members(
        s,
        t,
        members,
        a.source,
        a.change,
        by,
        granted::granter(s, a),
    ));
    trace.record(s, Stage::Effect(a));
    result
}

/// The permanents `a` applies to now, or none if it does not apply. A static ability's
/// first part begins only if its permanent still has the ability ([CR 613.6]): "If an effect
/// starts to apply in one layer and/or sublayer, it will continue to be applied to the same
/// set of objects in each other applicable layer and/or sublayer, even if the ability
/// generating the effect is removed during this process." A later part applies to the set
/// the first found, which `begun` holds.
///
/// [CR 613.6]: https://yawgatog.com/resources/magic-rules/#R6136
fn members<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    a: &Apply<L>,
    begun: Option<&L::Queue<Begun<L>, 32>>,
) -> Option<Bitboard<L::Slot>> {
    match (a.from, a.target) {
        (None, Target::Position(i)) => Some(Bitboard::single(s.battlefield()[position::<L>(i)])),
        (None, Target::Set(set)) => Some(s.locked_in(set)),
        (None, Target::Emblem { player, at }) => Some(emblems::members(s, t, a, player, at)),
        (None, Target::Graveyard { you, slot }) => {
            if s.lost_abilities_in_graveyard(t, slot) {
                None
            } else {
                Some(graveyards::members(s, t, a, you, slot))
            }
        }
        (None, Target::Lingering { you, at, begins }) => {
            if begins {
                Some(lingering::members(s, t, you, at))
            } else {
                carried_set(begun?, lingering::begun_from(at), a)
            }
        }
        (Some((from, true)), target) => {
            if !has_so_far(s, from, a) {
                return None;
            }
            Some(match target {
                Target::Position(i) => Bitboard::single(s.battlefield()[position::<L>(i)]),
                Target::Static(i) => {
                    let words = reader(s, a).map_or(Words::NONE, |by| by.words);
                    apply::static_members(s, t, i.into(), static_ability_of(s, t, from, a), words)
                }
                Target::Set(_) => unreachable!("a static ability locks in no set"),
                Target::Emblem { .. } | Target::Graveyard { .. } | Target::Lingering { .. } => {
                    unreachable!("an ability of an emblem or a card is on no permanent")
                }
            })
        }
        (Some((from, false)), _) => carried_set(begun?, from.into(), a),
        (None, Target::Static(_)) => unreachable!("a resolved effect names no ability"),
    }
}

/// The set that the first part of the effect that `a` is a later part of found, if it began.
fn carried_set<L: Layout>(
    begun: &L::Queue<Begun<L>, 32>,
    from: u16,
    a: &Apply<L>,
) -> Option<Bitboard<L::Slot>> {
    begun
        .iter()
        .find(|b| (b.from, b.order, b.grant_source) == (from, a.order, a.grant_source))
        .and_then(|b| b.members)
}

/// Whether the permanent at `from` still has the static ability `a` is a part of as its
/// effect comes up. An ability of its face, if no effect so far removed it. A granted one was
/// found granted by the run of the layers before ([`Granted`]), and in that run's layers 1
/// to 5 it is present, as no layer 6 effect has yet applied to take it away; from layer 6 on,
/// if the permanent has a row of the table of grants that has granted it again in this run.
fn has_so_far<L: Layout>(s: &Rederive<'_, L>, from: L::Index, a: &Apply<L>) -> bool {
    let at = position::<L>(from);
    if a.order & merged::MERGED != 0 {
        return merged::has_so_far(s, at);
    }
    if a.order & GRANTED == 0 {
        return s.has_ability_so_far(at, AbilityIx::new(a.order));
    }
    a.layer < Layer::Ability || granted::granted_so_far(s, at, a)
}

/// A battlefield position the layout's index names, as a `usize`.
#[inline]
fn position<L: Layout>(i: L::Index) -> usize {
    i.into()
}
