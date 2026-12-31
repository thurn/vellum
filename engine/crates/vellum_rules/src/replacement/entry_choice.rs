//! Choices a permanent's own replacement asks as the permanent enters, and the counters they
//! add: riot's and unleash's additional counter ([`Rewrite::MayAddCounter`]), devour's
//! sacrifice and amplify's reveal ([`Rewrite::ForEach`]), and tribute ([`Rewrite::Tribute`]).
//!
//! Riot ([CR 702.136a]): "“Riot” means “You may have this permanent enter with an additional
//! +1/+1 counter on it. If you don't, it gains haste.”" Unleash's first ability ([CR 702.98a]):
//! "“Unleash” means “You may have this permanent enter with an additional +1/+1 counter on it”
//! and “This permanent can't block as long as it has a +1/+1 counter on it.”"
//!
//! Each replacement modifies how the permanent enters, so its choice is made before it enters
//! (see [CR 614.12a]): "If a replacement effect that modifies how a permanent enters the battlefield
//! requires a choice, that choice is made before the permanent enters the battlefield." Each is
//! asked once the move's other replacements have applied. The keywords given when riot's
//! counter is declined are a continuous effect on the permanent that starts as it arrives
//! ([`gain_otherwise`]) and lasts for as long as it stays on the battlefield, whoever controls
//! it.
//!
//! Implements: CR 702.136, CR 702.98a, CR 702.82, CR 702.38a, CR 702.104
//!
//! [CR 702.136a]: https://yawgatog.com/resources/magic-rules/#R702136a
//! [CR 702.98a]: https://yawgatog.com/resources/magic-rules/#R70298a
//! [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a

mod all_counters;
mod changed;
mod counter_kinds;
mod devoured;
mod discards;
mod moves;
mod processing;
mod size;

use super::{Move, answer, entering_values, selected_copy};
use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityIx, Keywords, Prompt, Purpose, Replaced, Rewrite};
use crate::casting::parts::process;
use crate::continuous::{layers, rule_change};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt, collapse};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{AbilityMask, CounterKind, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};
pub use changed::EntryChange;
pub(crate) use changed::changed_as_entered;
pub(super) use counter_kinds::chosen_counters;
pub(crate) use counter_kinds::with_chosen_counters;
pub(super) use devoured::remember_devoured;
pub(super) use moves::exile;
use moves::{return_to_hand, sacrifice};
pub(super) use processing::agrees;
use vellum_card::{ChosenKind, EntryAction, Filter};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::filter::{creature_types, subtypes_share_creature_type};
use vellum_kernel::{Number as _, UnsignedNumber as _};

/// Whether tribute was paid for an arriving permanent
/// ([`Entry::tribute`](super::event::Entry::tribute)).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tribute<C> {
    #[default]
    NotPaid,
    /// `by`, the opponent chosen for tribute, puts `counters` of the permanent's entering +1/+1
    /// counters, not its controller (see CR 122.6a).
    Paid { by: Seat, counters: C },
}

/// The first replacement of the object in `slot`'s own entering that `pick` accepts, read on
/// the face it enters with as `m` says with the copy it chose, if it has one it would keep on
/// the battlefield ([`layers::lost_entering`], see CR 614.12). A permanent that enters as a
/// copy of something else has the copied face's abilities only.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
fn own_choice<L: Layout, T>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    m: &Move<L>,
    pick: impl Fn(Rewrite) -> Option<T>,
) -> Result<Option<T>, Full> {
    let copied = selected_copy(sink, m.slot);
    let face = entering_values(s, t, m.slot, m.entry, copied).face(t);
    let Some((n, found, ability)) = (0u8..).zip(face.abilities).find_map(|(n, a)| {
        let r = a.replacement()?;
        if r.replaces != Replaced::ThisEnters {
            return None;
        }
        pick(r.rewrite).map(|found| (n, found, a))
    }) else {
        return Ok(None);
    };
    if layers::lost_entering(s, t, m.slot, m.entry, face, copied)?.contains(AbilityIx::new(n)) {
        return Ok(None);
    }
    crate::coverage::hit(ability);
    Ok(Some(found))
}

/// How many objects `action` may choose in all, for a permanent that enters with `x` as its X.
fn most_chosen(action: EntryAction, x: u32) -> u32 {
    match action {
        EntryAction::Sacrifice
        | EntryAction::SacrificeForThatMany
        | EntryAction::SacrificeForSize
        | EntryAction::RevealFromHand
        | EntryAction::ExileAnyFromYourGraveyard
        | EntryAction::RemoveAllCounters
        | EntryAction::RemoveEveryCounter
        | EntryAction::DiscardForCounters(_) => u32::MAX,
        EntryAction::ExileFromGraveyard => x,
        EntryAction::ExileOneFromAnyGraveyard
        | EntryAction::ExileOneFromYourGraveyard
        | EntryAction::ReturnToHand => 1,
        EntryAction::Process(n) => u32::from(n),
    }
}

/// Applies a [`Rewrite::ForEach`] replacement to `m`, a move onto the battlefield whose other
/// replacements have applied: its controller chooses objects one pick at a time, each offering
/// the end first, through the record of answers ([`answer`]), takes the replacement's action
/// with them, and the permanent enters with `per` +1/+1 counters for each. The choice is not a
/// target, so hexproof and protection do not stop it. `batch` is the objects of the batch of
/// moves under way.
///
/// Devour ([CR 702.82a]): "“Devour N” means “As this object enters, you may sacrifice any
/// number of creatures. This permanent enters with N +1/+1 counters on it for each creature
/// sacrificed this way.”" Devour [quality] sacrifices the permanents its filter accepts instead
/// ([CR 702.82c]). The choice is among the other permanents its controller controls, and the
/// permanents chosen are sacrificed at once, before any object of the batch moves, so the
/// devouring permanent is not on the battlefield to see them die, and nothing entering with it
/// can be chosen. They are sacrificed to the permanent's own replacement effect, which is what
/// their events name as their cause, and each one that dies triggers what a creature dying
/// triggers. The number sacrificed is what the permanent "devoured" ([CR 702.82b]): "“It
/// devoured” means “sacrificed as a result of its devour ability as it entered the
/// battlefield.”" It is remembered only in a game with a card that asks
/// ([`remember_devoured`]).
///
/// "Sacrifice any number of creatures. This creature's power becomes the total power of those
/// creatures" ([`EntryAction::SacrificeForSize`]) sacrifices as devour does and gives no counters
/// ([`size::sacrificed`]). A size that dice decide is settled here too ([`size::rolled`]).
///
/// "Devour X, where X is the number of creatures devoured this way"
/// ([`EntryAction::SacrificeForThatMany`]) is devour with that number as its N. "As this enters,
/// remove all counters from all permanents" ([`EntryAction::RemoveEveryCounter`]) asks nothing.
/// The permanent is not on the battlefield yet, and of two that enter together, the first takes
/// every counter (see CR 614.12).
///
/// Amplify ([CR 702.38a]): "“Amplify N” means “As this object enters, reveal any number of
/// cards from your hand that share a creature type with it. This permanent enters with N +1/+1
/// counters on it for each card revealed this way. You can't reveal this card or any other cards
/// that are entering the battlefield at the same time as this card.”" The choice is among the
/// cards in its controller's hand that its filter accepts, read with the permanent as "it", and
/// each card chosen is revealed to every player (see CR 701.20a).
///
/// "As this enters, exile up to X creature cards from your graveyard": X is what its spell was
/// cast with, and 0 for a permanent that no spell became (see [CR 107.3m]). The choice is among the
/// cards of its controller's graveyard that the filter accepts, and not a card that enters now.
/// The cards are exiled at once, and those that reach exile are counted. Once the permanent has
/// entered, they are exiled with it ([`link_exiled`]).
///
/// "As this enters, exile a creature card from a graveyard"
/// ([`EntryAction::ExileOneFromAnyGraveyard`]), or from your graveyard alone
/// ([`EntryAction::ExileOneFromYourGraveyard`]): mandatory if there is a card the filter accepts
/// (see [CR 614.12a]). The card is exiled with the permanent ([`link_exiled`],
/// see [CR 607.2b]), and no counters are added (`per` is 0).
///
/// "As this enters, you may put two cards your opponents own from exile into their owners'
/// graveyards" ([`EntryAction::Process`]): a yes or no first, then exactly that many cards, and the
/// counters once for all of them ([`processing`]).
///
/// "As Indominus Rex enters, discard any number of creature cards. It enters with a flying counter on
/// it if a card discarded this way has flying" ([`EntryAction::DiscardForCounters`]): the cards are
/// discarded at once, and then their keywords are read ([`discards`]). Neither the permanent itself
/// nor another object of `batch` can be one of them (see CR 614.13a).
///
/// A printed card with devour or amplify enters with no counters of another kind, so the
/// counters join any +1/+1 counters it already enters with. Out of line: only a game with a card
/// that chooses as it enters comes here.
///
/// [CR 702.82a]: https://yawgatog.com/resources/magic-rules/#R70282a
/// [CR 702.82b]: https://yawgatog.com/resources/magic-rules/#R70282b
/// [CR 702.82c]: https://yawgatog.com/resources/magic-rules/#R70282c
/// [CR 702.38a]: https://yawgatog.com/resources/magic-rules/#R70238a
/// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
#[cold]
#[inline(never)]
pub(crate) fn for_each<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut m: Move<L>,
    batch: &[L::Slot],
) -> Result<Move<L>, Full> {
    let own = own_choice(s, t, sink, &m, |rewrite| {
        let (Rewrite::ForEach { .. } | Rewrite::EnterWithRolledBasePt { .. }) = rewrite else {
            return None;
        };
        Some(rewrite)
    })?;
    let player = super::entering_player(s, m.slot, m.entry.controller);
    if let Some(Rewrite::EnterWithRolledBasePt { sides }) = own {
        return size::rolled(s, t, sink, m, player, sides);
    }
    let Some(Rewrite::ForEach {
        action,
        per,
        filter,
    }) = own
    else {
        return Ok(m);
    };
    let able = candidates(s, t, Some(sink), m.slot, player, action, filter, batch);
    if let EntryAction::RemoveEveryCounter = action {
        let removed = all_counters::remove(s, t, sink, (m.slot, player), able)?;
        return with_counters(m, removed, per);
    }
    let (prompt, about) = match action {
        // The card type the question names, "Sacrifice any number of creatures", where the
        // filter is one.
        EntryAction::Sacrifice
        | EntryAction::SacrificeForThatMany
        | EntryAction::SacrificeForSize => {
            let types = if let Filter::Types(types) = *filter {
                types.0
            } else {
                0
            };
            (
                Prompt::new(Purpose::Sacrifice).count(types),
                Bitboard::single(m.slot),
            )
        }
        // The offered cards identify the hand to show for a reveal pick.
        EntryAction::RevealFromHand => {
            let purpose = if matches!(filter, Filter::SharesCreatureTypeWithThis) {
                Purpose::Amplify
            } else {
                Purpose::RevealAsEnters
            };
            (Prompt::new(purpose).count(u16::from(per)), Bitboard::EMPTY)
        }
        EntryAction::ExileFromGraveyard
        | EntryAction::ExileOneFromAnyGraveyard
        | EntryAction::ExileOneFromYourGraveyard
        | EntryAction::ExileAnyFromYourGraveyard => {
            (Prompt::new(Purpose::ExileCost), Bitboard::single(m.slot))
        }
        EntryAction::ReturnToHand => (
            Prompt::new(Purpose::ReturnToHandCost),
            Bitboard::single(m.slot),
        ),
        EntryAction::Process(_) => (Prompt::new(Purpose::Process), Bitboard::single(m.slot)),
        EntryAction::RemoveAllCounters | EntryAction::RemoveEveryCounter => {
            (Prompt::remove_all_counters_each(), Bitboard::single(m.slot))
        }
        EntryAction::DiscardForCounters(_) => {
            (Prompt::discard_any_number(), Bitboard::single(m.slot))
        }
    };
    let limit = most_chosen(action, m.entry.x.to_u32_saturating());
    // The objects that can't be picked again. A stack of identical tokens can be, once for each.
    let mut picked = Bitboard::EMPTY;
    if let EntryAction::Process(_) = action
        && (able.is_empty() || !processing::agrees(s, sink, m.slot, player)?)
    {
        return Ok(m);
    }
    // Every pick in order.
    let mut order = <L::Queue<L::Slot, OPTIONS>>::default();
    loop {
        let left = able & !picked;
        let taken = u32::try_from(order.len()).unwrap_or(u32::MAX);
        if left.is_empty() || taken >= limit {
            break;
        }
        if let EntryAction::ExileOneFromAnyGraveyard
        | EntryAction::ExileOneFromYourGraveyard
        | EntryAction::Process(_) = action
        {
            // Exactly as many as the limit.
            let most = u8::try_from(limit - taken).unwrap_or(u8::MAX);
            let offered = if let EntryAction::Process(_) = action {
                process::offered(s, t, player, left, most)?
            } else {
                collapse(s, left)
            };
            let prompt = prompt.most(u16::from(most));
            let d =
                Decision::objects(player, DecisionKind::ChooseObject, offered, prompt).about(about);
            match d.candidates.object(answer(s, sink, &d)?) {
                Some(p) => {
                    order.push(p)?;
                    moves::use_up(s, &mut picked, order.as_slice(), p);
                }
                None => break,
            }
        } else {
            let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
            options.push(Opt::Done)?;
            Candidates::<L>::extend_options(&mut options, collapse(s, left), |out, p| {
                out.push(Opt::Object(p))
            })?;
            let most = (s.count_objects(able) - u64::from(taken)).min(u64::from(limit - taken));
            let most = u16::try_from(most).unwrap_or(u16::MAX);
            let d = Decision::options(player, DecisionKind::ChooseUpTo, options, prompt.most(most))
                .about(about);
            match d.candidates.option(answer(s, sink, &d)?) {
                Some(Opt::Object(p)) => {
                    order.push(p)?;
                    moves::use_up(s, &mut picked, order.as_slice(), p);
                }
                _ => break,
            }
        }
    }
    let sizes = matches!(action, EntryAction::SacrificeForSize);
    if order.is_empty() && !sizes {
        return Ok(m);
    }
    let picked = moves::one_by_one(s, sink, order.as_slice())?;
    if sizes {
        return size::sacrificed(s, t, sink, m, picked);
    }
    let mut chosen = picked.count();
    match action {
        // "If you do": only a permanent that left the battlefield was returned.
        EntryAction::ReturnToHand => {
            chosen = return_to_hand(s, t, sink, m.slot, picked)?;
            if chosen == 0 {
                return Ok(m);
            }
        }
        // A card that a replacement keeps in exile was still put into a graveyard as far as "if you
        // do" asks.
        EntryAction::Process(_) => {
            processing::pay(s, t, sink, m.slot, player, picked, able)?;
            chosen = 1;
        }
        // One for each counter removed, not for each permanent.
        EntryAction::RemoveAllCounters | EntryAction::RemoveEveryCounter => {
            chosen = all_counters::remove(s, t, sink, (m.slot, player), picked)?;
        }
        EntryAction::DiscardForCounters(kinds) => {
            discards::for_counters(s, t, sink, &mut m, (player, picked), (kinds, per))?;
            return Ok(m);
        }
        EntryAction::Sacrifice | EntryAction::SacrificeForThatMany => {
            m.entry.devoured_matching = devoured::matching(s, t, sink, &m, (player, picked))?;
            sacrifice(s, t, sink, m.slot, picked)?;
            m.entry.devoured = L::Count::try_from_u64(u64::from(chosen)).ok_or(Full::here())?;
            if let EntryAction::SacrificeForThatMany = action {
                chosen = chosen.checked_mul(chosen).ok_or(Full::here())?;
            }
        }
        EntryAction::SacrificeForSize => unreachable!("its totals are settled above"),
        EntryAction::RevealFromHand => {
            for &card in order.iter() {
                s.reveal(sink, player, card);
            }
        }
        EntryAction::ExileFromGraveyard
        | EntryAction::ExileOneFromAnyGraveyard
        | EntryAction::ExileOneFromYourGraveyard
        | EntryAction::ExileAnyFromYourGraveyard => {
            exile(s, t, sink, m.slot, player, picked)?;
            let exiled = picked & s.in_zone(Zone::Exile);
            chosen = exiled.count();
            if exiled.is_empty() {
                return Ok(m);
            }
            let by = m.slot;
            (sink.exiled).extend(
                exiled
                    .sorted(|card| card)
                    .into_iter()
                    .map(|card| (by, card)),
            );
        }
    }
    with_counters(m, chosen, per)
}

/// `m`, whose permanent enters with `per` +1/+1 counters for each of `number`, all put on it at
/// once.
fn with_counters<L: Layout>(mut m: Move<L>, number: u32, per: u8) -> Result<Move<L>, Full> {
    if number == 0 || per == 0 {
        return Ok(m);
    }
    let count = L::Count::try_from_u64(u64::from(number) * u64::from(per)).ok_or(Full::here())?;
    m.entry.enters_with(CounterKind::PlusOne, count)?;
    Ok(m)
}

/// Asks `player` to reveal a card `filter` accepts from their hand as the permanent in `slot`
/// enters, if they hold one, and reveals the one picked
/// ([`Rewrite::EntersTappedUnlessRevealOrControl`], [`Rewrite::RevealOrControlCounter`]). Whether
/// one was revealed. The choice is made
/// before the permanent enters (see [CR 614.12a]): "If a replacement effect that modifies how a
/// permanent enters the battlefield requires a choice, that choice is made before the permanent
/// enters the battlefield."
///
/// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
#[cold]
#[inline(never)]
pub(crate) fn revealed_to_enter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    filter: &Filter,
) -> Result<bool, Full> {
    let Some(d) = reveal_decision(s, t, slot, player, filter)? else {
        return Ok(false);
    };
    match d.candidates.option(answer(s, sink, &d)?) {
        Some(Opt::Object(card)) => {
            s.reveal(sink, player, card);
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Whether the land in `slot` enters untapped: `player` controls what it names, where
/// `rewrite` lets that do ([`Rewrite::EntersTappedUnlessRevealOrControl`]), and so is not asked,
/// or reveals a card from their hand ([`Rewrite::EntersTappedUnlessReveal`]).
#[cold]
#[inline(never)]
pub(crate) fn shown<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    rewrite: Rewrite,
) -> Result<bool, Full> {
    let (Rewrite::EntersTappedUnlessRevealOrControl(filter)
    | Rewrite::EntersTappedUnlessReveal(filter)) = rewrite
    else {
        return Ok(false);
    };
    let or_control = matches!(rewrite, Rewrite::EntersTappedUnlessRevealOrControl(_));
    Ok(
        or_control && super::controls_at_least(s, t, player, 1, filter)
            || revealed_to_enter(s, t, sink, slot, player, filter)?,
    )
}

/// The question of [`revealed_to_enter`], if `player` holds a card to reveal.
fn reveal_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    filter: &Filter,
) -> Result<Option<Decision<L>>, Full> {
    let able = candidates(
        s,
        t,
        None,
        slot,
        player,
        EntryAction::RevealFromHand,
        filter,
        &[],
    );
    if able.is_empty() {
        return Ok(None);
    }
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Done)?;
    Candidates::<L>::extend_options(&mut options, collapse(s, able), |out, p| {
        out.push(Opt::Object(p))
    })?;
    let prompt = Prompt::new(Purpose::RevealForMana).most(1);
    // The offered cards identify the hand to show, as they do for amplify.
    let decision = Decision::options(player, DecisionKind::ChooseUpTo, options, prompt);
    Ok(Some(decision))
}

/// What the land in `slot`, being played by `player` with face `face`, asks to reveal before it
/// enters ([`Rewrite::EntersTappedUnlessRevealOrControl`]): nothing if they control what
/// it names or hold nothing to show.
#[cold]
#[inline(never)]
pub(crate) fn reveal_question<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    face: &crate::card::Face,
) -> Result<Option<Decision<L>>, Full> {
    for replacement in face.abilities.iter().filter_map(Ability::replacement) {
        if let Rewrite::EntersTappedUnlessRevealOrControl(filter) = replacement.rewrite
            && !super::controls_at_least(s, t, player, 1, filter)
        {
            return reveal_decision(s, t, slot, player, filter);
        }
        if let Rewrite::EntersTappedUnlessReveal(filter) = replacement.rewrite {
            return reveal_decision(s, t, slot, player, filter);
        }
    }
    Ok(None)
}

/// Whether `player` holds a card `filter` accepts, which they could reveal to have a land enter
/// untapped ([`Rewrite::EntersTappedUnlessRevealOrControl`]).
pub(crate) fn holds_to_reveal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    filter: &Filter,
) -> bool {
    let words = crate::card::Words::NONE;
    let hand = s.only_cards(s.zone(ZoneKey::Of(player, Zone::Hand)));
    !hand
        .filter(|card| filter.matches(s, t, card, player, &words))
        .is_empty()
}

/// The objects `player` may choose for the [`Rewrite::ForEach`] of the permanent in `slot`:
/// the other permanents they control that `filter` accepts, to sacrifice, the cards in their
/// hand it accepts with the permanent as "this", to reveal, the cards in their graveyard it
/// accepts, to exile, or the cards their opponents own in exile. None is the permanent itself or
/// another object of `batch`, which enters at the same time (CR 702.38a).
///
/// A permanent that enters as a copy shares creature types as what it copies does, and has that
/// card's amplify (see [CR 707.5]): "If the text that's being copied includes any abilities that
/// replace the enters-the-battlefield event (such as 'enters with' or 'as [this] enters'
/// abilities), those abilities will take effect."
///
/// [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075
#[allow(clippy::too_many_arguments)]
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: Option<&Sink<L>>,
    slot: L::Slot,
    player: Seat,
    action: EntryAction,
    filter: &Filter,
    batch: &[L::Slot],
) -> Bitboard<L::Slot> {
    let words = crate::card::Words::NONE;
    match action {
        EntryAction::Sacrifice
        | EntryAction::SacrificeForThatMany
        | EntryAction::SacrificeForSize => s
            .battlefield()
            .iter()
            .copied()
            .filter(|&p| {
                p != slot
                    && s.controller(p) == player
                    && filter.matches(s, t, p, player, &words)
                    && !crate::continuous::rule_change::cant_be_sacrificed(s, t, p)
            })
            .collect(),
        EntryAction::RevealFromHand => {
            let this = crate::filter::source_as_x(slot);
            let amplify = matches!(filter, Filter::SharesCreatureTypeWithThis);
            let hand = s.only_cards(s.zone(ZoneKey::Of(player, Zone::Hand)));
            let copied = sink.and_then(|sink| selected_copy(sink, slot));
            let copied_types =
                (copied.filter(|_| amplify)).map(|values| values.excepted_subtypes(t));
            hand.filter(|card| {
                card != slot
                    && !(amplify && batch.contains(&card))
                    && match copied_types {
                        Some(types) => {
                            subtypes_share_creature_type(t, creature_types(s, t, card), types)
                        }
                        None => filter.matches_x(s, t, card, player, &words, this),
                    }
            })
        }
        EntryAction::DiscardForCounters(_) => {
            let hand = s.only_cards(s.zone(ZoneKey::Of(player, Zone::Hand)));
            hand.filter(|card| {
                card != slot && !batch.contains(&card) && filter.matches(s, t, card, player, &words)
            })
        }
        EntryAction::ReturnToHand => s
            .battlefield()
            .iter()
            .copied()
            .filter(|&p| {
                p != slot && s.controller(p) == player && filter.matches(s, t, p, player, &words)
            })
            .collect(),
        EntryAction::Process(n) => processing::candidates(s, slot, player, n, batch),
        EntryAction::RemoveAllCounters | EntryAction::RemoveEveryCounter => {
            all_counters::candidates(s, t, slot, player, filter)
        }
        EntryAction::ExileFromGraveyard
        | EntryAction::ExileOneFromYourGraveyard
        | EntryAction::ExileAnyFromYourGraveyard => {
            let graveyard = s.only_cards(s.zone(ZoneKey::Of(player, Zone::Graveyard)));
            graveyard.filter(|card| {
                card != slot && !batch.contains(&card) && filter.matches(s, t, card, player, &words)
            })
        }
        EntryAction::ExileOneFromAnyGraveyard => {
            let graveyards = s.only_cards(s.in_zone(Zone::Graveyard));
            graveyards.filter(|card| {
                card != slot && !batch.contains(&card) && filter.matches(s, t, card, player, &words)
            })
        }
    }
}

/// Links the cards that the permanents of a batch exiled as they entered to those permanents,
/// once they are on the battlefield (see [CR 607.2b]): "The second ability refers only to cards
/// in the exile zone that were put there as a direct result of a replacement event caused by the
/// first ability." So a permanent that leaves and returns finds none of them (see CR 400.7).
///
/// [CR 607.2b]: https://yawgatog.com/resources/magic-rules/#R6072b
#[cold]
#[inline(never)]
pub(super) fn link_exiled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    for (permanent, card) in std::mem::take(&mut sink.exiled) {
        if s.permanent_at(permanent).is_none() {
            continue;
        }
        let source = s.object_ref(permanent);
        let cards = Bitboard::single(card);
        let game = &mut Game::new(s, t, sink);
        // The ability is one of the card the permanent is as it enters.
        let (by, _) = game.state.definition(permanent).record(t);
        crate::objects::linked::link_by(game, cards, source, by)?;
    }
    Ok(())
}

/// Applies a [`Rewrite::Tribute`] replacement to `m`, a move onto the battlefield whose other
/// replacements have applied ([CR 702.104a]): "“Tribute N” means “As this creature enters,
/// choose an opponent. That player may put an additional N +1/+1 counters on it as it
/// enters.”" Its controller chooses the opponent, which asks nothing where there is only one
/// (see CR 102.2), and that opponent answers [`Purpose::Tribute`] through the record of answers
/// ([`answer`]). On a yes the counters join the permanent's other entering counters, and the permanent remembers that tribute was paid
/// ([CR 702.104b]): "This condition is true if the opponent chosen as a result of the tribute
/// ability didn't have the creature enter the battlefield with +1/+1 counters as specified by
/// the creature's tribute ability." A player with no opponent pays nothing. Out of line: only a
/// game with a card that chooses as it enters comes here.
///
/// [CR 702.104a]: https://yawgatog.com/resources/magic-rules/#R702104a
/// [CR 702.104b]: https://yawgatog.com/resources/magic-rules/#R702104b
#[cold]
#[inline(never)]
pub(crate) fn tribute<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut m: Move<L>,
) -> Result<Move<L>, Full> {
    let Some(n) = own_choice(s, t, sink, &m, |rewrite| {
        if let Rewrite::Tribute(n) = rewrite {
            Some(n)
        } else {
            None
        }
    })?
    else {
        return Ok(m);
    };
    let player = super::entering_player(s, m.slot, m.entry.controller);
    // Nobody can choose to put counters where none can be put (see CR 101.2), so tribute isn't paid.
    let entering = super::Entering {
        entry: m.entry,
        copied: selected_copy(sink, m.slot),
        controller: player,
        compleated: None,
    };
    if rule_change::entering_cant_get_counters(s, t, m.slot, CounterKind::PlusOne, entering)? {
        return Ok(m);
    }
    let about = Bitboard::single(m.slot);
    let Some(choose) =
        crate::interpret::catalog::player_decision(s, player, ChosenKind::Opponent, about)?
    else {
        return Ok(m);
    };
    let chosen = choose.candidates.option(answer(s, sink, &choose)?);
    let ChosenValue::Player(opponent) = crate::interpret::catalog::player_value(chosen) else {
        unreachable!("an opponent chosen among the players offered")
    };
    let mut list = <L::Queue<Opt<L>, OPTIONS>>::default();
    list.push(Opt::Yes)?;
    list.push(Opt::No)?;
    let prompt = Prompt::new(Purpose::Tribute).count(u16::from(n));
    let d = Decision::options(opponent, DecisionKind::YesNo, list, prompt).about(about);
    if d.candidates.option(answer(s, sink, &d)?) != Some(Opt::Yes) {
        return Ok(m);
    }
    let count = L::Count::try_from_u64(u64::from(n)).ok_or(Full::here())?;
    m.entry.enters_with(CounterKind::PlusOne, count)?;
    m.entry.tribute = Tribute::Paid {
        by: opponent,
        counters: count,
    };
    Ok(m)
}

/// The question whether the permanent in `slot` enters with an additional counter of `kind`,
/// asked of `player` about the entering permanent, with the counter kind's index in
/// [`CounterKind::ALL`] as its `most`: [`Purpose::Riot`] where declining gives the keywords
/// `otherwise`, and [`Purpose::EntryCounter`] where it gives nothing.
fn question<L: Layout>(
    player: crate::ids::Seat,
    slot: L::Slot,
    kind: CounterKind,
    otherwise: Keywords,
) -> Result<Decision<L>, Full> {
    let mut list = <L::Queue<Opt<L>, OPTIONS>>::default();
    list.push(Opt::Yes)?;
    list.push(Opt::No)?;
    let index = CounterKind::ALL
        .iter()
        .position(|&k| k == kind)
        .unwrap_or(0);
    let purpose = if otherwise.is_empty() {
        Purpose::EntryCounter
    } else {
        Purpose::Riot
    };
    let prompt = Prompt::new(purpose).most(u16::try_from(index).unwrap_or(0));
    Ok(Decision::options(player, DecisionKind::YesNo, list, prompt).about(Bitboard::single(slot)))
}

/// How many choices of an additional counter one permanent may be asked as it enters before the
/// game continues in the `Large` state representation, whose lists grow.
const MOST_COUNTERS: usize = 4;

/// The choices of an additional counter the permanent `m` moves has as it enters
/// ([`Rewrite::MayAddCounter`]), each the kind of counter and the keywords it gains otherwise:
/// its own, and then those other permanents would grant it on the battlefield, as "Other
/// Spiders you control have riot." grants an entering Spider riot (see [CR 614.12]): "Some
/// replacement effects modify how a permanent enters the battlefield. ... To determine which
/// replacement effects apply and how they apply, check the characteristics of the permanent as
/// it would exist on the battlefield, taking into account ... continuous effects that already
/// exist and would apply to the permanent." The state as it would be with the object entered is
/// made only in a game with a card that grants such a choice.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
fn counter_choices<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    m: &Move<L>,
) -> Result<L::Queue<Option<(CounterKind, Keywords)>, MOST_COUNTERS>, Full> {
    let mut found: L::Queue<Option<(CounterKind, Keywords)>, MOST_COUNTERS> = Default::default();
    let choice = |a: &Ability| {
        let r = a.replacement()?;
        match (r.replaces, r.rewrite) {
            (Replaced::ThisEnters, Rewrite::MayAddCounter { kind, otherwise }) => {
                Some((kind, otherwise))
            }
            _ => None,
        }
    };
    let copied = selected_copy(sink, m.slot);
    let face = entering_values(s, t, m.slot, m.entry, copied).face(t);
    if face.abilities.iter().any(|a| choice(a).is_some()) {
        let lost = layers::lost_entering(s, t, m.slot, m.entry, face, copied)?;
        for (n, ability) in (0u8..).zip(face.abilities) {
            if let Some(own) = choice(ability)
                && !lost.contains(AbilityIx::new(n))
            {
                crate::coverage::hit(ability);
                found.push(Some(own))?;
            }
        }
    }
    if t.can(Capability::GrantsEntryChoice) {
        layers::entered(s, t, m.slot, m.entry, copied, |entered| {
            for (_, ability) in entered.granted_abilities(t, m.slot) {
                if let Some(granted) = choice(ability) {
                    crate::coverage::hit(ability);
                    found.push(Some(granted))?;
                }
            }
            Ok(())
        })??;
    }
    Ok(found)
}

/// Applies the [`Rewrite::MayAddCounter`] replacements of `m`, a move onto the battlefield whose
/// other replacements have applied ([`counter_choices`]). Its controller answers a [`question`]
/// for each, through the record of answers ([`answer`]), because each instance of riot works
/// separately ([CR 702.136b]): "If a permanent has multiple instances of riot, each works
/// separately." On a yes, the counter joins any the permanent already enters with of that kind.
/// On a no, the permanent arrives with the keywords the replacement gives otherwise, haste for
/// riot (CR 702.136a: "If you don't, it gains haste."). Out of line: only a game with a card
/// that chooses as it enters comes here.
///
/// [CR 702.136b]: https://yawgatog.com/resources/magic-rules/#R702136b
#[cold]
#[inline(never)]
pub(crate) fn adding_counter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut m: Move<L>,
) -> Result<Move<L>, Full> {
    let choices = counter_choices(s, t, sink, &m)?;
    let player = super::entering_player(s, m.slot, m.entry.controller);
    for &(kind, otherwise) in choices.iter().flatten() {
        let d = question(player, m.slot, kind, otherwise)?;
        if d.candidates.option(answer(s, sink, &d)?) == Some(Opt::Yes) {
            m.entry.enters_with(kind, L::Count::ONE)?;
        } else {
            m.entry.otherwise = m.entry.otherwise.union(otherwise);
        }
    }
    Ok(m)
}

/// Has the permanent that just arrived, whose controller declined an additional counter, gain
/// `keywords`, what its replacement gives otherwise, for as long as it stays on the
/// battlefield: an effect of its own card that a change of control does not end. Riot's haste
/// (see CR 702.136a) lasts indefinitely, as Burning-Tree Vandal's rulings say. Out of line:
/// only a permanent that declined riot's counter comes here.
#[cold]
#[inline(never)]
pub(crate) fn gain_otherwise<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: vellum_kernel::reference::Permanent<L>,
    keywords: Keywords,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let (card, _) = s.definition(slot).record(t);
    let one = s.permanents_in(Bitboard::single(slot));
    s.start_effect_on_set(
        card,
        one,
        &[vellum_kernel::effects::LayerChange::AddKeywords(keywords)],
        vellum_kernel::store::Duration::Indefinite,
    )
}
