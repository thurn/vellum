//! The conspire and the casualty that rule changes in force give the spells a player casts
//! ([`Governed::GrantConspire`], [`Governed::GrantConspireFrom`], [`Governed::GrantCasualty`],
//! [`Governed::GrantFirstCastKeyword`]), as "Each red or green instant or
//! sorcery spell you cast has conspire." does: the casts that pay for them, and how many instances
//! the spell has (see CR 702.78a, see CR 702.153a).
//!
//! Implements: none. The casting options define the costs and the abilities.

use crate::card::{AddedKeyword, CastingIx, Castings, Face, FaceIx, Governed, Words};
use crate::continuous::rule_change;
use crate::continuous::spell_cost::is_the_first;
use crate::decision::{OPTIONS, Opt};
use crate::filter::{self, Evaluate as _};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{RuleId, RuleKind, Rules, State, Zone};
use crate::table::GameTable;

use super::super::costs::From;
use super::refusal::{leaving_hand, refused_apart};
use super::{Situation, parts};

/// Appends the cast of `face` of the card in `slot` for `costs`, which passed the checks of a cast
/// from `from` with `increase`, and then the same cast with each number of the instances of conspire,
/// offspring, casualty and sticker kicker that rule changes give the spell. Each only adds a cost (see CR 702.78a),
/// so a spell that can't be cast without it can't be cast with it. One test of the table in a game
/// with no card that gives one.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn push<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    costs: Castings,
    from: From,
    increase: u8,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    out.push(Opt::cast(slot, face, costs))?;
    if t.keyed_grants().gives_keywords() {
        push_given(s, t, now, slot, face, costs, from, increase, out)?;
    }
    Ok(())
}

/// [`push`]'s casts that pay for a given keyword. Each keyword is paid for beside every combination
/// of those before it, the cast that pays for none included.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn push_given<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    costs: Castings,
    from: From,
    increase: u8,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let first = out.as_slice().len() - 1;
    if !t.rules_of(RuleKind::GrantOffspring).is_empty() {
        super::given_offspring::push(s, t, now, slot, face, costs, from, increase, out)?;
    }
    for keyword in t.keyed_grants().keywords() {
        if matches!(keyword, AddedKeyword::Offspring(_)) {
            continue;
        }
        for before in first..out.as_slice().len() {
            let Opt::Cast { how, .. } = out.as_slice()[before] else {
                unreachable!("the casts just pushed");
            };
            let costs = how.costs();
            push_copied(s, t, now, slot, face, costs, from, increase, keyword, out)?;
        }
    }
    Ok(())
}

/// [`push`]'s casts that pay for `keyword`, a given conspire, casualty or sticker kicker, out of line: only a game
/// with a card that gives it comes here.
///
/// The instances are equal, so a cast names how many of them it pays for and not which. An instance
/// that the face prints is paid for before them (see [CR 702.78b]): "If a spell has multiple instances
/// of conspire, each is paid separately and triggers based on its own payment, not any other
/// instance of conspire." The printed one costs the same and can't end before the spell is cast.
/// Casualty's are too (see CR 702.153b), and a printed casualty of another number is another cost.
/// Each sticker kicker is a kicker of its own (see CR 702.33h).
///
/// A cast has room for as many as the face's own options leave ([`Castings::room`]), which the
/// keywords of the game share. No card that a rule gives either keyword lists more than two options, so there
/// is room for two at least, and a further instance is not offered.
///
/// [CR 702.78b]: https://yawgatog.com/resources/magic-rules/#R70278b
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    clippy::too_many_arguments,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn push_copied<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face_index: FaceIx,
    costs: Castings,
    from: From,
    increase: u8,
    keyword: AddedKeyword,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let face = s.copiable(slot).turned(t, face_index).face(t);
    let prints_unpaid = (0..).zip(face.casting).any(|(index, option)| {
        *option == keyword.option() && !costs.contains(CastingIx::new(index))
    });
    if prints_unpaid {
        return Ok(());
    }
    if (s.rules_for(now.player))
        .common(t.rules_of(kind(keyword)))
        .is_empty()
    {
        return Ok(());
    }
    // What the spell is, and the colors to share, are those of the face that is cast, which the card
    // may not have up.
    let turned = (s.object(slot).face() != face_index).then(|| s.proposed_as(slot, face_index));
    let proposed = turned.as_deref().unwrap_or(s);
    // Off the stack a split card has the colors of both halves (see CR 709.4), and the spell has
    // those of one.
    let half = if s.copiable(slot).shape(t).is_split() {
        Some(on_the_stack(s, t, slot, face_index, now.player)?)
    } else {
        None
    };
    let spell = half.as_deref().unwrap_or(proposed);
    let zone = Some(s.object(slot).zone());
    let count = instances(spell, t, now.player, slot, keyword, zone, false);
    if count == 0 {
        return Ok(());
    }
    debug_assert!(
        Castings::room(face) > 0,
        "a face that lists four options has no room for a given keyword"
    );
    for paid in 1..=count {
        let Some(costs) = (t.keyed_grants()).with_keyword(costs, face, keyword, paid) else {
            break;
        };
        let refused = refused_apart(
            proposed, t, now, slot, face_index, face, costs, from, increase, true, &mut false,
        );
        let shares = || match &half {
            Some(half) => parts::spell_payable(half, t, now.player, slot, face, costs),
            None => Ok(true),
        };
        if refused.is_some() || !shares()? {
            break;
        }
        out.push(Opt::cast(slot, face_index, costs))?;
    }
    Ok(())
}

/// `s` with the card in `slot` on the stack as the spell `face` of `player`.
fn on_the_stack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: FaceIx,
    player: Seat,
) -> Result<Box<State<L>>, Full> {
    let mut after = if s.object(slot).zone() == Zone::Outside {
        let mut inside = Box::new(s.clone());
        inside.admit_offered(t, slot);
        leaving_hand(&inside, t, slot)?
    } else {
        leaving_hand(s, t, slot)?
    };
    let spell = (after.spell(after.object_ref(slot))).expect("a card just put on the stack");
    after.become_spell(spell, face, player);
    Ok(after)
}

/// The kind of the rule changes that give `keyword`.
const fn kind(keyword: AddedKeyword) -> RuleKind {
    match keyword {
        AddedKeyword::Offspring(_) => RuleKind::GrantOffspring,
        AddedKeyword::Conspire => RuleKind::GrantConspire,
        AddedKeyword::Casualty(_) => RuleKind::GrantCasualty,
        AddedKeyword::StickerKicker(_) => RuleKind::GrantStickerKicker,
    }
}

/// How many instances of `keyword`, conspire, casualty or sticker kicker, the rule changes in force give the spell
/// in `slot`, which `player`
/// casts or has cast: one for each permanent or emblem that says so, and one for each other rule in
/// force, which a resolved spell or ability started. A rule about only the first such spell of a turn
/// asks whether the spell `is_cast`, and so is counted, or only offered. A rule about spells cast
/// from some zones reads `zone`, where the spell is cast from. The filter reads the object in `slot` as it is in `s`, with the
/// colors that an effect gives it. The derived state must be up to date.
pub(in crate::casting) fn instances<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    keyword: AddedKeyword,
    zone: Option<Zone>,
    is_cast: bool,
) -> usize {
    let kind = kind(keyword);
    let in_force = (s.rules_for(player)).common(t.rules_of(kind));
    if in_force.is_empty() {
        return 0;
    }
    let accepts = |&id: &RuleId| {
        let what = t.rule(id).what;
        if let Governed::GrantConspireFrom { from, .. } = what
            && !zone.is_some_and(|zone| from.takes_cast_from(zone))
        {
            return false;
        }
        let (Governed::GrantConspire(spells)
        | Governed::GrantConspireFrom { spells, .. }
        | Governed::GrantCasualty { spells, .. }
        | Governed::GrantStickerKicker { spells, .. }
        | Governed::GrantFirstCastKeyword { spells, .. }) = what
        else {
            unreachable!("a rule that gives conspire, casualty or sticker kicker");
        };
        // Casualty 1 and casualty 2 are different keywords here, since they cost differently.
        what.added_keyword() == Some(keyword)
            && is_the_first(s, t, id, player, is_cast)
            && spells.matches(s, t, slot, player, &Words::NONE)
    };
    let mut made = 0;
    let mut unmade = in_force;
    rule_change::each_maker(s, t, kind, &mut |_, id, controller| {
        if filter::is_for(&t.rule(id).players, player, controller) && accepts(&id) {
            made += 1;
            unmade = unmade.without(Rules::NONE.with(id));
        }
    });
    // A rule in force that no permanent or emblem makes is that of a resolved effect.
    made + unmade.iter().filter(accepts).count()
}

/// The options of `costs` past the list of `face` that paid for a conspire or a casualty which the
/// spell in `slot` that `player` has cast no longer has, because what gave it has left. The derived
/// state must be up to date. A sticker kicker has nothing that
/// triggers on the cast, so its caller never asks about one.
#[cold]
#[inline(never)]
pub(in crate::casting) fn lapsed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Castings {
    let grants = t.keyed_grants();
    let mut lapsed = Castings::NONE;
    for keyword in grants.keywords() {
        if matches!(keyword, AddedKeyword::Offspring(_)) {
            continue;
        }
        let given = instances(s, t, player, slot, keyword, s.cast_from(slot), true);
        let paid = (costs.granted(face))
            .filter(|&index| face.casting_option_with(index, grants) == keyword.option());
        for index in paid.skip(given) {
            lapsed = lapsed.with(index.get());
        }
    }
    lapsed
}
