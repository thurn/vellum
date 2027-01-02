//! Splice ([CR 702.47]): cards revealed from their caster's hand as a spell is cast, whose
//! rules text the spell gains, paying each card's splice cost as an additional cost.
//!
//! [CR 702.47]: https://yawgatog.com/resources/magic-rules/#R70247
//!
//! A card with splice lists [`vellum_card::Ability::splice_onto`], a static ability that works
//! in the hand. As a spell is cast, once it is on the stack and before its modes and targets
//! (see CR 601.2b), its caster may pick cards from their hand one at a time
//! ([`CastStep::Splice`], [`Purpose::Splice`]) among those whose splice accepts the spell, whose
//! text can have its targets chosen now and whose cost can be paid with the rest
//! ([`candidates`]). Each card picked is revealed and remembered on the spell
//! ([`Memo::Spliced`]), in the order picked. Its splice cost adds to the spell's total cost
//! ([`add_costs`]), its targets follow the spell's own ([`target_spec`]), and its spell
//! ability runs after the spell's own as the spell resolves ([`resolve`]). The memos leave
//! with the spell ([CR 702.47e]): "The spell loses any splice changes once it leaves the
//! stack for any reason." A copy of the spell copies them ([`copy`]), as it copies every
//! choice made for the spell (see CR 707.10).
//!
//! All of it runs only in a game with a card with splice ([`Capability::Splice`]).
//!
//! [CR 702.47e]: https://yawgatog.com/resources/magic-rules/#R70247e
//!
//! Implements: CR 702.47

use vellum_card::{
    Ability, AbilityKind, Castings, Cost, CostPart, Face, ModePicks, OneAtATime, Prompt, Purpose,
    SpecIx, TargetSpec,
};
use vellum_kernel::filter::Names;
use vellum_kernel::memos::Memo;

use crate::bitboard::Bitboard;
use crate::card::Flow;
use crate::continuous::rule_change::cant_gain_life;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Number, Queue};
use crate::replacement::event::Sink;
use crate::resolution::Resolution;
use crate::state::{
    CastKind, Casting, ObjectRef, Shares, StackEntry, StackItem, State, Target, TargetPlace,
    TargetPlaces, Zone, ZoneKey, placed,
};
use crate::table::{Capability, GameTable};

use super::costs::{Payability, total_cost};
use super::parts;
use super::steps::top;
use super::targets::costs as target_costs;
use super::targets::{Itself, targetable};

/// The card spliced onto the spell in `slot` `n`th, counting from 0, if there is one.
fn spliced_at<L: Layout>(s: &State<L>, slot: L::Slot, n: usize) -> Option<L::Card> {
    s.memos(slot)
        .iter()
        .filter_map(|memo| {
            if let Memo::Spliced(card) = memo {
                Some(card)
            } else {
                None
            }
        })
        .nth(n)
}

/// The cards spliced onto the spell in `slot`, in the order they were spliced.
fn spliced<L: Layout>(s: &State<L>, slot: L::Slot) -> impl Iterator<Item = L::Card> + '_ {
    (0..).map_while(move |n| spliced_at(s, slot, n))
}

/// The spell ability and the splice of the printed face of `card`, a card with splice. The
/// rules text a spliced card adds is its spell ability (see CR 702.47a).
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a hand, and the text it adds, are its printed face"
)]
fn text_of<L: Layout>(t: &GameTable, card: L::Card) -> Option<(&'static Ability, Cost)> {
    let face = t.def(card).front();
    let (_, cost) = face.abilities.iter().find_map(Ability::splice)?;
    Some((face.spell_ability()?, cost))
}

/// Whether the spell in `slot` has any card spliced onto it. One AND in a game with no card
/// with splice.
#[inline]
pub(crate) fn has_spliced<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    t.can(Capability::Splice) && spliced(s, slot).next().is_some()
}

/// The parts of the splice costs of the cards spliced onto the spell in `slot` that are not
/// mana. None for a card not being cast, and in a game with no card with splice.
///
/// The iterator holds only a place in the list, and finds each part from the start. Every check of
/// a spell's other costs reads it, nearly always in a game with no card with splice, where the
/// state of the nested iterators cost more to build than the spell's own parts did to read.
#[inline]
fn spliced_parts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> impl Iterator<Item = &'static CostPart> {
    let mut places = if t.can(Capability::Splice) {
        0..usize::MAX
    } else {
        0..0
    };
    std::iter::from_fn(move || places.next().and_then(|n| spliced_part(s, t, slot, n)))
}

/// The part `n`th of [`spliced_parts`], counting from 0.
#[cold]
#[inline(never)]
fn spliced_part<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    n: usize,
) -> Option<&'static CostPart> {
    spliced(s, slot)
        .filter_map(|card| text_of::<L>(t, card))
        .flat_map(|(_, cost)| cost.parts())
        .nth(n)
}

/// The parts that are not mana of the total cost of casting `face`, the spell in `slot`, with
/// the options `costs`: those of [`Face::cost_parts`], then those of the splice costs of the
/// cards spliced onto it, which are additional costs too ([CR 702.47a]): "you pay [cost] as an
/// additional cost to cast that spell."
///
/// [CR 702.47a]: https://yawgatog.com/resources/magic-rules/#R70247a
pub(crate) fn cost_parts<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    slot: L::Slot,
    face: &'a Face,
    costs: Castings,
) -> impl Iterator<Item = &'static CostPart> + use<'a, L> {
    OneAtATime(
        face.cost_parts(costs, t.keyed_grants())
            .chain(spliced_parts(s, t, slot)),
    )
}

/// Whether the spell has no [`CostPart`] to check. [`Castings::FREE`] alone adds no part,
/// but a free cast can still have options such as kicker, or costs from the face or splice.
/// A permission that charges life for the mana value is checked separately by [`super::life_for_mana`].
#[inline]
pub(super) fn no_cost_parts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    face.additional_cost.is_empty()
        && matches!(costs, Castings::NONE | Castings::FREE)
        && !(t.can(Capability::Splice) && spliced_parts(s, t, slot).next().is_some())
}

/// Whether an opponent of `player` can gain life, as "An opponent gains 5 life" needs one to
/// (see [CR 119.7]): "a cost that involves having that player gain life can't be paid".
///
/// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
pub(super) fn gainers<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
) -> impl Iterator<Item = Seat> + 'a {
    s.opponents_of(player)
        .in_seat_order()
        .filter(move |&opponent| !cant_gain_life(s, t, opponent))
}

/// Whether an object with the names `names` has the same name as a card spliced onto the spell in
/// `slot` (see CR 201.2a).
pub(crate) fn has_name_of_spliced<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    names: Names,
) -> bool {
    spliced(s, slot).any(|card| is_named_as::<L>(t, card, names))
}

/// Whether an object with the names `names` has the same name as the printed card `card`.
pub(crate) fn is_named_as<L: Layout>(t: &GameTable, card: L::Card, names: Names) -> bool {
    names.include(t.def(card).name)
}

/// Whether the text of a card spliced onto the spell `entry` may ask its controller a question
/// as it resolves, so that the spell's resolution can pause (see CR 702.47b: the effects of
/// the main spell happen first, then each spliced card's).
pub(crate) fn text_may_ask<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> bool {
    let Some(spell) = entry.spell() else {
        return false;
    };
    spliced(s, spell.slot).any(|card| text_of::<L>(t, card).is_some_and(|(text, _)| text.asks()))
}

/// The cards in the hand of the player casting `c` that they may splice onto its spell now
/// ([CR 702.47a]): "You may reveal this card from your hand as you cast a [quality] spell."
/// One whose splice accepts the spell; not one already spliced onto it ([CR 702.47b]): "You
/// can’t splice any one card onto the same spell more than once." The spell remembers which
/// card each memo is of, so of several copies of one card in the hand, as many can be spliced
/// as there are. Not one whose text can't have its targets chosen ([CR 702.47b]): "You can’t
/// choose to use a splice ability if you can’t make the required choices (targets, etc.) for
/// that card’s rules text." And not one whose cost can't be paid with the spell's and the
/// cards' already spliced, and with what some legal targets of them all add (see CR 601.2f), so the casting can always be completed. A card
/// whose text is modal is never offered: its modes would be chosen apart from the spell's.
///
/// [CR 702.47a]: https://yawgatog.com/resources/magic-rules/#R70247a
/// [CR 702.47b]: https://yawgatog.com/resources/magic-rules/#R70247b
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a hand has the abilities of its printed face"
)]
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Bitboard<L::Slot>, Full> {
    let entry = top(s);
    let StackItem::Spell { object, .. } = entry.item else {
        return Ok(Bitboard::EMPTY);
    };
    if !matches!(c.kind, CastKind::Spell(_)) || entry.ability_in(t).is_none() {
        return Ok(Bitboard::EMPTY);
    }
    let player = c.player;
    let hand = s.zone(ZoneKey::Of(player, Zone::Hand));
    let mut found = Bitboard::EMPTY;
    for slot in s.unstacked(hand).sorted(|slot| slot) {
        let Some((quality, _)) = s
            .copiable(slot)
            .face(t)
            .abilities
            .iter()
            .find_map(Ability::splice)
        else {
            continue;
        };
        let (card, _) = s.definition(slot).record(t);
        let Some((text, _)) = text_of::<L>(t, card) else {
            continue;
        };
        // The spell remembers which card it was spliced with, not which copy: copies of one
        // card are alike to splice, so as many of them as were spliced are passed over, from the
        // first in the hand, and each copy is spliced at most once.
        let earlier = hand.filter(|other| other < slot && s.definition(other).record(t).0 == card);
        let used = spliced(s, object.slot).filter(|&c| c == card).count();
        if usize::try_from(s.unstacked(earlier).count()).unwrap_or(usize::MAX) < used
            || text.modes().is_some()
            || !quality.matches(s, t, object.slot, player, &s.words_of(object.slot))
            || !targetable(s, t, Some(text), player, Itself::top(entry), 0, None)
        {
            continue;
        }
        let mut trial = s.clone();
        trial.remember(object.slot, Memo::Spliced(card))?;
        let trial_entry = top(&trial);
        let face = t.def(trial_entry.card()).face(trial_entry.face());
        let costs = trial_entry.costs();
        if !parts::spell_payable(&trial, t, player, object.slot, face, costs)? {
            continue;
        }
        let cost = total_cost(&trial, t, trial_entry, c)?;
        let payability = Payability::of(&trial, t, trial_entry);
        if target_costs::covers(&trial, t, c, trial_entry, &payability, cost)? {
            found.insert(slot);
        }
    }
    Ok(found)
}

/// Whether the casting `c` asks which cards to splice onto its spell: there is one it may
/// splice ([`candidates`]). Out of line: only a game with a card with splice comes here.
#[cold]
#[inline(never)]
pub(super) fn asks<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Result<bool, Full> {
    Ok(!candidates(s, t, c)?.is_empty())
}

/// The question of [`crate::state::CastStep::Splice`]: the next card to splice, or the end,
/// option 0 ([`Purpose::Splice`]).
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    list.push(Opt::Done)?;
    for slot in s.unstacked(candidates(s, t, c)?).sorted(|slot| slot) {
        list.push(Opt::Object(slot))?;
    }
    Ok(Decision::options(
        c.player,
        DecisionKind::ChooseUpTo,
        list,
        Prompt::new(Purpose::Splice),
    ))
}

/// Splices the card the answer to [`decision`] picked, if it picked one: the spell remembers
/// it, and it is revealed to every player ([CR 702.47a]): "You may reveal this card from your
/// hand". It stays in its owner's hand. Returns whether a card was picked.
///
/// [CR 702.47a]: https://yawgatog.com/resources/magic-rules/#R70247a
#[cold]
#[inline(never)]
pub(super) fn choose<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<bool, Full> {
    let ((Some(Opt::Object(slot)), _) | (None, Some(slot))) = (option, object) else {
        return Ok(false);
    };
    let spell = top(s).spell().expect("a spell being cast").slot;
    let (card, _) = s.definition(slot).record(t);
    s.remember(spell, Memo::Spliced(card))?;
    #[allow(
        clippy::disallowed_methods,
        reason = "a card in a hand has the abilities of its printed face"
    )]
    // Splice, and the spell ability whose text the spell gains (see CR 702.47a).
    for ability in t.def(card).front().abilities {
        if ability.splice().is_some() || ability.kind() == AbilityKind::Spell {
            crate::coverage::hit(ability);
        }
    }
    s.reveal(sink, c.player, slot);
    Ok(true)
}

/// `cost`, the spell in `slot`'s cost, with the splice cost of each card spliced onto it
/// added ([CR 702.47a]): "you pay [cost] as an additional cost to cast that spell."
///
/// [CR 702.47a]: https://yawgatog.com/resources/magic-rules/#R70247a
#[cold]
#[inline(never)]
pub(super) fn add_costs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    cost: vellum_card::ManaCost<u64>,
) -> vellum_card::ManaCost<u64> {
    spliced(s, slot).fold(cost, |cost, card| {
        let Some((_, splice)) = text_of::<L>(t, card) else {
            return cost;
        };
        cost.map_generic(|_| 0u8)
            .plus(splice.mana)
            .map_generic(|generic| cost.generic.saturating_add(u64::from(generic)))
    })
}

/// The number of target specs of the spell `entry`'s own text: its spell ability's, or those
/// of its chosen modes.
fn own_specs<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> usize {
    let Some(ability) = entry.ability_in(t) else {
        return 0;
    };
    let modes = match (ability.modes(), entry.spell()) {
        (Some(_), Some(spell)) => s.spell_modes(spell.slot),
        _ => ModePicks::default(),
    };
    specs_of(ability, modes)
}

/// The number of target specs of `ability`, or of its `modes` if it is modal.
fn specs_of(ability: &Ability, modes: ModePicks) -> usize {
    match ability.modes() {
        Some(modal) => (modal.chosen(modes)).map(|mode| mode.targets.len()).sum(),
        None => ability.targets().len(),
    }
}

/// The target spec at `spec` of the spell `entry`, counting past the specs of its own text
/// into those of the cards spliced onto it, in the order they were spliced: the targets of a
/// spliced card's text are chosen after the spell's own, as one list (see CR 601.2c). `None`
/// past the last.
pub(crate) fn target_spec<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: SpecIx,
) -> Option<&'static TargetSpec> {
    let spell = entry.spell()?;
    let left = spec.index().checked_sub(own_specs(s, t, entry))?;
    spec_among::<L>(t, &mut spliced(s, spell.slot), left)
}

/// The target spec at `left` among those of the texts of `cards`, in order.
fn spec_among<L: Layout>(
    t: &GameTable,
    cards: &mut dyn Iterator<Item = L::Card>,
    mut left: usize,
) -> Option<&'static TargetSpec> {
    for card in cards {
        let (text, _) = text_of::<L>(t, card)?;
        let targets = text.targets();
        if let Some(found) = targets.get(left) {
            return Some(found);
        }
        left -= targets.len();
    }
    None
}

/// The target spec at `spec` of `spell`, a spell to copy whose own text is `ability` with the
/// modes `modes`, where it is that of a card spliced onto it ([`target_spec`]). A spell that has
/// left the stack is read as it last was there (see CR 608.2h). `None` for a spec of its own text.
#[cold]
#[inline(never)]
pub(crate) fn copied_spec<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: ObjectRef<L>,
    (ability, modes): (&Ability, ModePicks),
    spec: SpecIx,
) -> Option<&'static TargetSpec> {
    let left = spec.index().checked_sub(specs_of(ability, modes))?;
    if s.spell(spell).is_some() {
        return spec_among::<L>(t, &mut spliced(s, spell.slot), left);
    }
    let mut kept = (s.departed_spell(spell)?.choices()).filter_map(|memo| {
        if let Memo::Spliced(card) = memo {
            Some(card)
        } else {
            None
        }
    });
    spec_among::<L>(t, &mut kept, left)
}

/// The target specs of each card spliced onto the spell `entry`, in the order they were spliced.
pub(super) fn spliced_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> impl Iterator<Item = &'static [TargetSpec]> {
    (entry.spell().into_iter())
        .flat_map(|spell| spliced(s, spell.slot))
        .filter_map(|card| text_of::<L>(t, card).map(|(text, _)| text.targets()))
}

/// The specs of the spliced card holding the spec at `spec` among the targets of `entry`, and
/// the index of the first of them among those targets (see CR 702.47d).
#[cold]
#[inline(never)]
pub(super) fn target_group<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: SpecIx,
) -> Option<(&'static [TargetSpec], usize)> {
    let mut start = own_specs(s, t, entry);
    let target = spec.index();
    if target < start {
        return None;
    }
    for targets in spliced_targets(s, t, entry) {
        if target < start + targets.len() {
            return Some((targets, start));
        }
        start += targets.len();
    }
    None
}

/// Whether `target`, a target of a card spliced onto the spell `entry`, is still legal as the
/// spell resolves (see CR 608.2b).
pub(crate) fn still_legal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    target: Target<L>,
) -> bool {
    target_spec(s, t, entry, target.spec())
        .is_some_and(|spec| super::still_legal_for_spec(s, t, entry, spec, target))
}

/// Resolves a spell with cards spliced onto it: its own text, then each spliced card's text in
/// the order they were spliced ([CR 702.47b]): "choose the order in which their effects will
/// happen. The effects of the main spell must happen first." The spell is the source of each
/// ([CR 702.47c]): "Text gained by the spell that refers to a card by name refers to the spell
/// on the stack, not the card from which the text was copied." Each part sees only its own
/// targets, numbered from its own first spec. The spell was countered as it began to resolve
/// only if all of its targets, its own and the spliced cards', were illegal ([CR 702.47d]):
/// "Note that a spell with one or more targets won’t resolve if all of its targets are illegal
/// on resolution." Otherwise a part's illegal targets are only not affected by it (see
/// CR 608.2b).
///
/// [CR 702.47b]: https://yawgatog.com/resources/magic-rules/#R70247b
/// [CR 702.47c]: https://yawgatog.com/resources/magic-rules/#R70247c
/// [CR 702.47d]: https://yawgatog.com/resources/magic-rules/#R70247d
#[cold]
#[inline(never)]
pub(crate) fn resolve<'a, L: Layout>(
    game: &mut Game<'a, L>,
    resolution: &mut Resolution<'a, L>,
    own: &mut dyn FnMut(&mut Game<'a, L>, &mut Resolution<'a, L>) -> Flow,
) -> Flow {
    let spell = resolution.entry.spell().expect("a spell with splice").slot;
    let main = resolution.ability;
    let targets = std::mem::take(&mut resolution.entry.targets);
    let legal = std::mem::take(&mut resolution.legal);
    let shares = std::mem::take(&mut resolution.damage_shares);
    let mut from = own_specs(game.state, game.table, &resolution.entry);
    take_part(resolution, targets.as_slice(), &legal, &shares, 0, from);
    own(game, resolution)?;
    let mut picked = 0;
    while let Some(card) = spliced_at(game.state, spell, picked) {
        picked += 1;
        let Some((text, _)) = text_of::<L>(game.table, card) else {
            continue;
        };
        let to = from + text.targets().len();
        take_part(resolution, targets.as_slice(), &legal, &shares, from, to);
        from = to;
        resolution.ability = text;
        resolution.mode_specs = Some(text.targets());
        resolution.text_of = Some((card, crate::card::FaceIx::FRONT));
        let flow = own(game, resolution);
        resolution.ability = main;
        resolution.text_of = None;
        resolution.mode_specs = None;
        flow?;
    }
    Ok(())
}

/// Gives `resolution` the targets of `targets` whose specs are in `from..to`, renumbered from
/// 0, with which of them are legal and their damage shares.
fn take_part<L: Layout>(
    resolution: &mut Resolution<'_, L>,
    targets: &[Target<L>],
    legal: &TargetPlaces<L>,
    shares: &Shares<L>,
    from: usize,
    to: usize,
) {
    resolution.entry.targets.clear();
    resolution.legal = TargetPlaces::default();
    resolution.damage_shares = Shares::default();
    for (place, target) in placed(targets) {
        let spec = target.spec().index();
        if !(from..to).contains(&spec) {
            continue;
        }
        let local_place = TargetPlace::new(resolution.entry.targets.len());
        let share = shares.get(place);
        if !share.is_zero() {
            resolution.damage_shares.record(local_place, share);
        }
        if legal.contains(place) {
            resolution.legal.insert(local_place);
        }
        let local = SpecIx::new(u8::try_from(spec - from).expect("a spec within one text"));
        resolution
            .entry
            .targets
            .push_bounded(target.with_spec(local));
    }
}

/// The cards spliced onto the spell in `slot`, read before it leaves the stack and forgets them.
pub(crate) fn kept<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<L::Queue<L::Card, 4>, Full> {
    let mut cards: L::Queue<L::Card, 4> = Default::default();
    if t.can(Capability::Splice) {
        for card in spliced(s, slot) {
            cards.push(card)?;
        }
    }
    Ok(cards)
}

/// Has the copy in `to` remember the cards spliced onto the spell in `from`, which it copies
/// (see CR 707.10): "A copy of a spell or ability copies both the characteristics of the
/// spell or ability and all decisions made for it".
#[cold]
#[inline(never)]
pub(crate) fn copy<L: Layout>(s: &mut State<L>, from: L::Slot, to: L::Slot) -> Result<(), Full> {
    let mut i = 0;
    while let Some(card) = spliced_at(s, from, i) {
        s.remember(to, Memo::Spliced(card))?;
        i += 1;
    }
    Ok(())
}
