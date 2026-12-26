//! Playing a land: the special action and the questions a land asks as it enters.
//!
//! Implements: CR 116.2a, CR 116.3, CR 305.1, CR 702.187c

use crate::bitboard::Bitboard;
use crate::decision::{Choice, Decision, Opt};
use crate::engine::land_face;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::{Layout, Queue as _, index};
use crate::profile::Stops;
use crate::replacement::{
    self,
    event::{self, Entry, EntryChange, Reason, Sink},
};
use crate::saga;
use crate::state::{Pending, RuleKind, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};
use vellum_card::{FaceIx, Filter, Governed, Words};
use vellum_kernel::filter::Evaluate as _;

use vellum_kernel::query::Copiable;

mod limit;

/// Plays a land: a special action that puts it onto the battlefield. A land that enters
/// tapped unless its controller pays life asks them first, and one that chooses a value or a card
/// to copy as it enters asks them for it.
///
/// [CR 305.1](https://yawgatog.com/resources/magic-rules/#R3051): "Playing a land is a
/// special action; it doesn't use the stack (see rule 116). Rather, the player simply puts the
/// land onto the battlefield."
///
/// [CR 116.3](https://yawgatog.com/resources/magic-rules/#R1163): "If a player takes a special
/// action, that player receives priority afterward."
///
/// See [CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194): "If a cost or effect allows
/// a player to pay an amount of life greater than 0, the player may do so only if their life
/// total is greater than or equal to the amount of the payment."
///
/// The land is in its owner's hand, in exile under a permission to play it
/// ([`permitted_lands`], [`super::exiled::lands`]), which one for a single card each turn uses up
/// ([`super::exiled::use_for_land`]), in a graveyard or on top of a library under a
/// rule change ([`rule_lands`]), or in a graveyard under its own permission
/// ([`self_permitted_lands`]) or a permanent's, which it uses as it enters
/// ([`use_permanents_permission`]).
pub(crate) fn play_land<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    debug_assert!(matches!(
        s.object(slot).zone(),
        Zone::Hand | Zone::Exile | Zone::Graveyard | Zone::Library | Zone::Outside
    ));
    if cfg!(debug_assertions)
        && s.object(slot).zone() == Zone::Graveyard
        && let Some(ability) = own_permission(s, t, player, slot)
    {
        crate::coverage::hit(ability);
    }
    if t.can(Capability::ReadsExilers)
        && s.object(slot).zone() == Zone::Exile
        && !permitted_lands(s, t, player).contains(slot)
    {
        super::exiled::use_once_each_turn(s, t, player, slot, None)?;
    }
    if s.object(slot).zone() == Zone::Exile {
        limit::use_up(s, t, player, slot);
    } else if s.object(slot).zone() == Zone::Outside {
        limit::use_up(s, t, player, slot);
        s.admit_offered(t, slot);
        s.withdraw_offered()?;
    }
    s.count_land_played(player);
    if t.can(Capability::CastsExiled) && s.object(slot).zone() == Zone::Exile {
        super::exiled::use_for_land(s, t, player, slot)?;
    }
    if t.can_either(Capability::PlayedFromElsewhere, Capability::PlayedFromExile) {
        super::note_played(s, t, player, slot, s.object(slot).zone())?;
    }
    crate::stack::trigger::played_exiled_with(s, t, player, slot)?;
    s.give_priority(player);
    let face = land_face(s, t, slot).expect("a land face");
    let entry = Entry {
        face,
        controller: Some(player),
        ..Entry::default()
    };
    match life_to_ask(s, t, player, slot, entry)? {
        // "As this land enters, choose a basic land type. Then you may pay 2 life."
        Some(_) if t.can(Capability::ChoosesAsEnters) && chooses_only(s, t, slot, entry)? => {
            choose_or_enter(s, t, sink, slot, Asked::life(false))
        }
        Some(life) => {
            s.ask(Pending::EnterPayingLife {
                slot,
                life,
                chosen: None,
            });
            Ok(())
        }
        None => enter_or_choose(s, t, sink, slot, false),
    }
}

/// The life `player` is asked to pay for the land in `slot` so that it doesn't enter tapped, if
/// it has such an ability and they have that much life (see CR 119.4).
fn life_to_ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<Option<u8>, Full> {
    Ok(replacement::life_to_enter(s, t, slot, entry)?
        .filter(|&life| crate::game::life::can_pay(s, t, player, life)))
}

/// Whether the land in `slot` chooses a value as it enters and has no cost to enter, so that
/// the value is the first thing it asks for. Out of line: only a game with a card that chooses
/// as it enters comes here.
#[cold]
#[inline(never)]
fn chooses_only<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<bool, Full> {
    Ok(
        replacement::chosen_to_enter(s, t, slot, entry, None)?.is_some()
            && replacement::cost_to_enter(s, t, slot, entry, None)?.is_none(),
    )
}

/// What a land being played has asked before, for its next question and its entering to read.
#[derive(Clone, Copy)]
pub(crate) struct Asked<L: Layout> {
    /// Its controller pays the life it asked for ([`Pending::EnterPayingLife`]).
    pub pay_life: bool,
    /// The card it enters as a copy of ([`Pending::EnterCopying`]).
    pub copied: Option<L::Slot>,
}

impl<L: Layout> Asked<L> {
    /// The answer to whether to pay life alone, of a land that copies nothing.
    pub(crate) const fn life(pay_life: bool) -> Asked<L> {
        Asked {
            pay_life,
            copied: None,
        }
    }

    /// The values the land in `slot` enters with as a copy, if it is to be one. Its other
    /// questions are those of the copied card (see [CR 707.5]): "If the text that’s being
    /// copied includes any abilities that replace the enters-the-battlefield event (such as
    /// “enters with” or “as [this] enters” abilities), those abilities will take effect."
    ///
    /// [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075
    fn values(
        self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
    ) -> Result<Option<Copiable<L>>, Full> {
        match self.copied {
            None => Ok(None),
            Some(copied) => replacement::values_copied(s, t, slot, played(s, t, slot), copied),
        }
    }
}

/// Goes on with the land being played once its controller chose the value it asks for, option
/// `chosen.1` on page `chosen.0` of its catalog: asks for the life it also wants, unless
/// `asked` says that they already agreed to pay it, and otherwise puts it onto the
/// battlefield. A copy that enters tapped asks for no life, which would change nothing.
#[cold]
#[inline(never)]
pub(crate) fn enter_chosen<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    chosen: (u8, u8),
    asked: Asked<L>,
) -> Result<(), Full> {
    let entry = played(s, t, slot);
    let player = s.turn().active();
    if !asked.pay_life
        && asked.copied.is_none()
        && chooses_only(s, t, slot, entry)?
        && let Some(life) = life_to_ask(s, t, player, slot, entry)?
    {
        s.ask(Pending::EnterPayingLife {
            slot,
            life,
            chosen: Some(chosen),
        });
        return Ok(());
    }
    enter_answered(s, t, sink, slot, Some(chosen), asked)
}

/// Puts the land being played onto the battlefield with what its controller chose: the card it
/// copies, and the value, option `chosen.1` on page `chosen.0` of its catalog. Its entering
/// asks the same questions again, of the same candidates: first what to copy, then the value
/// page by page, where each page passed over was answered with its last option, "another card",
/// and the last with this answer.
#[cold]
#[inline(never)]
pub(crate) fn enter_answered<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    chosen: Option<(u8, u8)>,
    asked: Asked<L>,
) -> Result<(), Full> {
    let mut record: L::Queue<L::Index, ANSWERS> = Default::default();
    if let Some(d) = replacement::copy_question(s, t, slot, played(s, t, slot))?
        && asks(s, &d)
    {
        let copies = |c: Choice| d.candidates.option(c) == asked.copied.map(Opt::Object);
        let position = (0..d.len())
            .position(|i| copies(Choice::at(i)))
            .unwrap_or(0);
        record.push(index::<L>(position))?;
    }
    if let Some((page, picked)) = chosen {
        for _ in 0..page {
            record.push(index::<L>(catalog::PAGE))?;
        }
        record.push(index::<L>(picked.into()))?;
    }
    let done = (sink.asking.begin(record.as_slice(), false))
        .and_then(|()| enter_played(s, t, sink, slot, asked.pay_life));
    sink.asking.end();
    done
}

/// The most answers a land being played gives before it enters: what it copies, and eight pages
/// of a catalog.
const ANSWERS: usize = 9;

/// Whether the choice `d` is put to its player: one with a single answer is taken silently,
/// except by a profile that stops at every choice ([`replacement::answer`]).
fn asks<L: Layout>(s: &State<L>, d: &Decision<L>) -> bool {
    d.len() > 1 || s.profile().stops == Stops::Forced
}

/// Puts the land being played onto the battlefield, or first asks what it enters as a copy of
/// ([`Pending::EnterCopying`]), for the cost it enters only if its controller pays
/// ([`Pending::EnterPaying`]) or for the value it chooses as it enters
/// ([`Pending::EnterChoosing`]).
pub(crate) fn enter_or_choose<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    pay_life: bool,
) -> Result<(), Full> {
    if t.can(Capability::ChoosesAsEnters) {
        // What it copies comes first, since the other questions are the copied card's (see
        // CR 616.1c). With no card to copy there is no question.
        if let Some(d) = replacement::copy_question(s, t, slot, played(s, t, slot))?
            && d.len() > 1
        {
            s.ask(Pending::EnterCopying { slot, pay_life });
            return Ok(());
        }
        return enter_as(s, t, sink, slot, Asked::life(pay_life));
    }
    choose_or_enter(s, t, sink, slot, Asked::life(pay_life))
}

/// Goes on with the land being played once it is known what it enters as a copy of, if
/// anything: asks for the cost and the value of the card it copies, or its own.
#[cold]
#[inline(never)]
pub(crate) fn enter_as<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    asked: Asked<L>,
) -> Result<(), Full> {
    if asks_cost(s, t, sink, slot, asked)? {
        return Ok(());
    }
    choose_or_enter(s, t, sink, slot, asked)
}

/// The question of [`Pending::EnterCopying`].
#[cold]
#[inline(never)]
pub(crate) fn copying_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<Decision<L>, Full> {
    let d = replacement::copy_question(s, t, slot, played(s, t, slot))?;
    Ok(d.expect("a land that may enter as a copy"))
}

/// Asks the controller of the land being played for the cost it enters only if they pay
/// ([`Pending::EnterPaying`]): whether they pay an optional cost, or else which objects pay
/// it. Returns whether the land has such a cost. One they cannot pay asks nothing: the land
/// is put into its owner's graveyard ([`decline`]), and it was still played. Out of line:
/// only a game with a card that chooses as it enters comes here.
#[cold]
#[inline(never)]
fn asks_cost<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    asked: Asked<L>,
) -> Result<bool, Full> {
    let copied = asked.values(s, t, slot)?;
    let Some((cost, may)) = replacement::cost_to_enter(s, t, slot, played(s, t, slot), copied)?
    else {
        return Ok(false);
    };
    if replacement::payable_with(s, t, s.turn().active(), slot, cost).is_none() {
        decline(s, t, sink, slot)?;
        return Ok(true);
    }
    s.ask(Pending::EnterPaying {
        slot,
        pay_life: asked.pay_life,
        picked: (!may).then_some(Bitboard::EMPTY),
        copied: asked.copied,
    });
    Ok(true)
}

/// Uses the permission of a permanent that the land being played in `slot` relies on, if it is in a
/// graveyard and neither a rule change nor the card itself lets the active player play it from
/// there, and says what the land enters changed to under it. The land's questions come first, so
/// that what they find out is still known as the land enters.
fn use_permanents_permission<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<Option<EntryChange<L>>, Full> {
    let player = s.turn().active();
    if t.can(Capability::CastsFromGraveyard)
        && s.object(slot).zone() == Zone::Graveyard
        && !rule_lands(s, t, player).contains(slot)
        && own_permission(s, t, player, slot).is_none()
    {
        return super::graveyard::play_land(s, t, player);
    }
    Ok(None)
}

/// Puts the land being played into its owner's graveyard instead of onto the battlefield: its
/// cost to enter was not paid, so it never enters.
fn decline<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if s.object(slot).zone() == Zone::Graveyard {
        // It was played, though it never enters.
        use_permanents_permission(s, t, slot)?;
        return Ok(());
    }
    event::move_batch(
        s,
        t,
        sink,
        Bitboard::single(slot),
        Zone::Graveyard,
        Reason::Effect,
        Entry::default(),
    )
}

/// How the land being played in `slot` enters, before its replacements apply.
fn played<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Entry<L> {
    Entry {
        face: land_face(s, t, slot).expect("a land face"),
        controller: Some(s.turn().active()),
        tapped: enters_tapped_as_played(s, slot),
        ..Entry::default()
    }
}

/// Whether the permission the active player plays the card in `slot` under says "each land
/// played this way enters tapped" (see CR 614.1c).
fn enters_tapped_as_played<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    let player = s.turn().active();
    s.cast_permissions().any(|p| {
        p.terms.lands_tapped()
            && p.terms.player == player
            && p.card.slot == slot
            && s.is_current(p.card)
    })
}

/// The question of [`Pending::EnterPaying`]: while `picked` is `None`, whether to pay the cost
/// the land in `slot` enters only if paid; then the next object to pay it with.
pub(crate) fn paying_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    picked: Option<Bitboard<L::Slot>>,
    copied: Option<L::Slot>,
) -> Result<Decision<L>, Full> {
    let player = s.turn().active();
    let copied = Asked {
        pay_life: false,
        copied,
    }
    .values(s, t, slot)?;
    let (cost, _) = replacement::cost_to_enter(s, t, slot, played(s, t, slot), copied)?
        .expect("a land that enters only if paid");
    let able = replacement::payable_with(s, t, player, slot, cost).unwrap_or(Bitboard::EMPTY);
    match picked {
        None => replacement::whether_to_enter(player, cost, able),
        Some(picked) => Ok(replacement::pick_to_enter(s, player, cost, able, picked)),
    }
}

/// Applies an answer to [`Pending::EnterPaying`]: a yes asks for the objects, and each object
/// picked pays once there are enough, before the land enters. A no, or a cost that cannot
/// be paid, puts the land into its owner's graveyard instead.
pub(crate) fn answer_paying<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    asked: Asked<L>,
    picked: Option<Bitboard<L::Slot>>,
    answer: (Option<Opt<L>>, Option<L::Slot>),
) -> Result<(), Full> {
    let player = s.turn().active();
    let copied = asked.values(s, t, slot)?;
    let (cost, _) = replacement::cost_to_enter(s, t, slot, played(s, t, slot), copied)?
        .expect("a land that enters only if paid");
    let paying = match (picked, answer) {
        (None, (Some(Opt::Yes), _)) => Some(Bitboard::EMPTY),
        (Some(mut picked), (_, Some(object))) => {
            picked.insert(object);
            Some(picked)
        }
        _ => None,
    };
    let Some(picked) = paying else {
        return decline(s, t, sink, slot);
    };
    if !replacement::enough_to_enter::<L>(cost, picked) {
        s.ask(Pending::EnterPaying {
            slot,
            pay_life: asked.pay_life,
            picked: Some(picked),
            copied: asked.copied,
        });
        return Ok(());
    }
    replacement::pay_to_enter(s, t, sink, slot, player, cost, picked)?;
    choose_or_enter(s, t, sink, slot, asked)
}

/// Puts the land being played onto the battlefield, or first asks for the value, or the chapter
/// of a Saga with read ahead, that it chooses as it enters ([`Pending::EnterChoosing`]).
fn choose_or_enter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    asked: Asked<L>,
) -> Result<(), Full> {
    let copied = asked.values(s, t, slot)?;
    let entry = played(s, t, slot);
    let chooses = replacement::chosen_to_enter(s, t, slot, entry, copied)?.is_some()
        || (t.can(Capability::ReadAhead)
            && saga::played_land_chapter(s, t, (slot, s.turn().active()), entry, copied)?
                .is_some());
    if chooses {
        s.ask(Pending::EnterChoosing {
            slot,
            page: 0,
            pay_life: asked.pay_life,
            copied: asked.copied,
        });
        return Ok(());
    }
    if asked.copied.is_some() {
        return enter_answered(s, t, sink, slot, None, asked);
    }
    enter_played(s, t, sink, slot, asked.pay_life)
}

/// The question of [`Pending::EnterChoosing`]: page `page` of the catalog the land being played
/// in `slot` chooses a value of as it enters, and whether a later page follows it
/// ([`catalog::entering_page`]); or for a land that chooses no value, the chapter it starts on
/// ([`saga::played_land_chapter`]).
///
/// Out of line: only a game with a land that chooses as it enters asks it.
#[inline(never)]
pub(crate) fn choosing_page<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    page: u8,
    copied: Option<L::Slot>,
) -> Result<(Decision<L>, bool), Full> {
    let copied = Asked {
        pay_life: false,
        copied,
    }
    .values(s, t, slot)?;
    let (player, entry) = (s.turn().active(), played(s, t, slot));
    let Some(chosen) = replacement::chosen_to_enter(s, t, slot, entry, copied)? else {
        let d = saga::played_land_chapter(s, t, (slot, player), entry, copied)?;
        return Ok((d.expect("a land that chooses as it enters"), false));
    };
    let start = usize::from(page) * catalog::PAGE;
    catalog::entering_page(t, player, chosen, slot, start)
}

/// Moves the land being played from the zone it is in onto the battlefield, under the control
/// of the player playing it, who is the active player
/// (see [CR 305.3](https://yawgatog.com/resources/magic-rules/#R3053): "A player can’t play a land,
/// for any reason, if it isn't their turn.") and need not be its owner when a permission lets
/// them play it from exile. In a shared-deck game, a land played from the shared graveyard
/// gains that player as its owner. A land with an entry cost has been paid for by now.
pub(crate) fn enter_played<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    pay_life: bool,
) -> Result<(), Full> {
    let player = s.turn().active();
    let objects = Bitboard::single(slot);
    let changed = use_permanents_permission(s, t, slot)?;
    let mut entry = Entry {
        pay_life,
        cost_paid: true,
        changed,
        ..played(s, t, slot)
    };
    if s.object(slot).owner() == Some(player) {
        entry.controller = None;
        event::move_batch(s, t, sink, objects, Zone::Battlefield, Reason::Play, entry)
    } else {
        event::move_batch_by(
            s,
            t,
            sink,
            player,
            objects,
            Zone::Battlefield,
            Reason::Play,
            entry,
        )
    }
}

/// The land cards in exile that `player` may play now under a permission to play them
/// ([CR 116.2a](https://yawgatog.com/resources/magic-rules/#R1162a)): "To play a land, a
/// player puts that land onto the battlefield from the zone it was in (usually that player's
/// hand)." Only a permission that says "play" counts: "cast" never plays a land
/// (see [CR 305.9](https://yawgatog.com/resources/magic-rules/#R3059): "If an object is both a
/// land and another card type, it can be played only as a land. It can't be cast as a
/// spell."). The caller has found that `player` may play a land now. Out of line: only a game
/// with a casting permission comes here.
#[cold]
#[inline(never)]
pub(crate) fn permitted_lands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let mut lands = Bitboard::EMPTY;
    for p in s.cast_permissions() {
        if limit::lets_play(s, t, player, &p)
            && s.is_current(p.card)
            && matches!(s.object(p.card.slot).zone(), Zone::Exile | Zone::Outside)
            && land_face(s, t, p.card.slot).is_some()
            && !crate::continuous::rule_change::prohibits_land_from_zone(
                s,
                t,
                p.card.slot,
                s.object(p.card.slot).zone(),
                player,
            )
        {
            lands.insert(p.card.slot);
        }
    }
    lands
}

/// Whether a permission to play the lands that `lands` accepts covers the card in `slot` played
/// with its face `face`: the card's own characteristics where it is, or, of the back face of a
/// modal double-faced card, that face's (see [CR 712.9]).
///
/// [CR 712.9]: https://yawgatog.com/resources/magic-rules/#R7129
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the land is played with"
)]
fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    lands: Filter,
) -> bool {
    if face == FaceIx::FRONT {
        lands.matches(s, t, slot, player, &Words::NONE)
    } else {
        let face = s.copiable(slot).turned(t, face).face(t);
        crate::continuous::rule_change::accepts(lands, face, 0)
    }
}

/// The land cards `player` may play under a rule change that lets them play lands from
/// another zone ([CR 116.2a]): "To play a land, a player puts that land onto the battlefield
/// from the zone it was in (usually that player's hand)." Each rule names its zone: their
/// graveyard's land cards, or the top card of their library if it is a land ("You may play
/// lands from the top of your library"), and may accept only some of them ("You may play
/// historic lands"). Short-circuits in one bitwise AND when no such rule
/// is in force for `player`. Out of line: only a game with such a rule comes here.
///
/// [CR 116.2a]: https://yawgatog.com/resources/magic-rules/#R1162a
#[cold]
#[inline(never)]
pub(crate) fn rule_lands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let in_force =
        crate::continuous::rule_change::permissions(s, t, player, RuleKind::PlayLandsFrom);
    let mut lands = Bitboard::EMPTY;
    for zone in [Zone::Graveyard, Zone::Library] {
        // The lands each rule in force for this zone accepts.
        let accepted = || {
            in_force.iter().filter_map(|id| {
                let what = t.rule(id).what;
                let (from, lands) = if let Governed::PlayMatchingLandsFrom { zone, lands } = what {
                    (zone, lands)
                } else if let Governed::PlayLandsFrom(zone) = what {
                    (zone, Filter::Any)
                } else {
                    unreachable!("a rule of kind PlayLandsFrom")
                };
                (from == zone).then_some(lands)
            })
        };
        if accepted().next().is_none() {
            continue;
        }
        let cards = if zone == Zone::Library {
            s.library_cards_from_top(player).take(1).collect()
        } else {
            s.zone(ZoneKey::Of(player, zone))
        };
        lands |= cards.filter(|slot| {
            land_face(s, t, slot).is_some_and(|face| {
                accepted().any(|lands| accepts(s, t, player, slot, face, lands))
            }) && !crate::continuous::rule_change::prohibits_land_from_zone(
                s, t, slot, zone, player,
            )
        });
    }
    lands
}

/// The land cards in `player`'s graveyard that a permission of their own lets them play from
/// there ([`vellum_card::Ability::play_self_from`]), as mayhem without a cost does ([CR 702.187c]):
/// "“Mayhem” without a cost means “You may play this card from your graveyard if you discarded
/// it this turn.”" So may those that a permanent lets them play a land from among, as a card of one
/// permanent type. The permission's condition is read for `player`, so in a game whose players
/// share a graveyard only the one who discarded the card may play it. Out of line: only a game
/// with a card that changes land plays comes here.
///
/// [CR 702.187c]: https://yawgatog.com/resources/magic-rules/#R702187c
#[cold]
#[inline(never)]
pub(crate) fn self_permitted_lands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let by_permanent = if t.can(Capability::CastsFromGraveyard) {
        super::graveyard::lands(s, t, player)
    } else {
        Bitboard::EMPTY
    };
    by_permanent
        | s.zone(ZoneKey::Of(player, Zone::Graveyard)).filter(|slot| {
            own_permission(s, t, player, slot).is_some()
                && !crate::continuous::rule_change::prohibits_land_from_zone(
                    s,
                    t,
                    slot,
                    Zone::Graveyard,
                    player,
                )
        })
}

/// The ability of the land card in `slot`, in a graveyard, that lets `player` play it from
/// there now, if it has one.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed permission on the land face that would be played"
)]
fn own_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<&'static vellum_card::Ability> {
    let face = s.copiable(slot).turned(t, land_face(s, t, slot)?).face(t);
    face.abilities.iter().find(|ability| {
        ability.self_play_zone() == Some(Zone::Graveyard)
            && ability
                .condition()
                .is_none_or(|condition| crate::interpret::holds_for(s, t, slot, player, condition))
    })
}

/// The land cards of `cards` that `player` may play as a resolving effect lets them, as
/// "you may play the exiled card" does ([`vellum_card::CastFace::Played`]): none unless it is
/// their turn and they have a land play left (see [CR 305.2]): "A player can normally play one
/// land during their turn; however, continuous effects may increase this number." (see
/// [CR 305.3]): "A player can't play a land, for any reason, if it isn't their turn." The
/// effect sets aside only the main-phase and empty-stack timing. Out of line: only a game
/// with such an effect comes here.
///
/// [CR 305.2]: https://yawgatog.com/resources/magic-rules/#R3052
/// [CR 305.3]: https://yawgatog.com/resources/magic-rules/#R3053
#[cold]
#[inline(never)]
pub(crate) fn playable_during_resolution<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
    player: Seat,
) -> Bitboard<L::Slot> {
    if player != s.turn().active()
        || crate::continuous::land_plays::land_plays_left(s, t, player) == 0
    {
        return Bitboard::EMPTY;
    }
    cards.filter(|slot| {
        let zone = s.object(slot).zone();
        land_face(s, t, slot).is_some()
            && !crate::continuous::rule_change::prohibits_land_from_zone(s, t, slot, zone, player)
    })
}

/// `player` plays the land in `slot` while an effect resolves ([`playable_during_resolution`]
/// found it playable): it counts as their land play, and it is put onto the battlefield as a
/// land they play from their hand is ([CR 305.1]), without giving anyone priority. A land
/// that enters tapped unless its controller pays life asks them first, in the resolution.
///
/// [CR 305.1]: https://yawgatog.com/resources/magic-rules/#R3051
#[cold]
#[inline(never)]
pub(crate) fn play_during_resolution<L: Layout>(
    game: &mut crate::game::Game<'_, L>,
    resolution: &mut crate::resolution::Resolution<'_, L>,
    player: Seat,
    slot: L::Slot,
) -> Result<(), crate::card::Stop> {
    let (s, t) = (&*game.state, game.table);
    let face = land_face(s, t, slot).expect("a land face");
    let mut entry = Entry {
        face,
        controller: Some(player),
        ..Entry::default()
    };
    if let Some(life) = replacement::life_to_enter(s, t, slot, entry)?
        && crate::game::life::can_pay(s, t, player, life)
    {
        let pay = crate::card::Prompt::new(crate::card::Purpose::PayLife).count(u16::from(life));
        let about = Bitboard::single(slot);
        entry.pay_life = crate::interpret::choices::yes_no(game, resolution, player, pay, about)?;
    }
    game.state.count_land_played(player);
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    if t.can_either(Capability::PlayedFromElsewhere, Capability::PlayedFromExile) {
        super::note_played(s, t, player, slot, s.object(slot).zone())?;
    }
    crate::stack::trigger::played_exiled_with(s, t, player, slot)?;
    let objects = Bitboard::single(slot);
    if s.object(slot).owner() == Some(player) {
        entry.controller = None;
        event::move_batch(s, t, sink, objects, Zone::Battlefield, Reason::Play, entry)?;
    } else {
        let (to, reason) = (Zone::Battlefield, Reason::Play);
        event::move_batch_by(s, t, sink, player, objects, to, reason, entry)?;
    }
    Ok(())
}
