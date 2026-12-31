//! The questions a land being played asks before it moves, and their answers: what it enters as
//! a copy of, the cost it enters for, the value it chooses and its additional counters.
//!
//! Implements: none. These are the parent module's playing of a land.

use super::{chooses_only, decline, enter_played, land_player, life_to_ask, played};
use crate::bitboard::Bitboard;
use crate::decision::{Choice, Decision, Opt};
use crate::fixed::Full;
use crate::interpret::catalog;
use crate::layout::{Layout, Queue as _, index};
use crate::profile::Stops;
use crate::replacement::{self, event::Sink};
use crate::saga;
use crate::state::{EntryAnswers, Pending, State};
use crate::table::{Capability, GameTable};
use vellum_card::FaceIx;
use vellum_kernel::chosen::ANOTHER;
use vellum_kernel::query::Copiable;

/// What a land being played has asked before, for its next question and its entering to read.
#[derive(Clone, Copy)]
pub(crate) struct Asked<L: Layout> {
    /// The face it is played with ([`Opt::PlayLandFace`]).
    pub face: FaceIx,
    /// Its controller pays the life it asked for ([`Pending::EnterPayingLife`]).
    pub pay_life: bool,
    /// The card it enters as a copy of ([`Pending::EnterCopying`]).
    pub copied: Option<L::Slot>,
}

impl<L: Layout> Asked<L> {
    /// A land played with its face `face`, before its first question.
    pub(crate) const fn new(face: FaceIx) -> Asked<L> {
        Asked {
            face,
            pay_life: false,
            copied: None,
        }
    }

    /// The values the land in `slot` enters with as a copy, if it is to be one: of the card an
    /// effect has it copy, of the one its controller chose, or both in that order. Its other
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
        Ok(self.foreseen(s, t, slot)?.values)
    }

    /// The values of [`Asked::values`], and where among its questions the move asks to order the
    /// effects that have the land enter as a copy. Those apply before its own ability that may
    /// have it enter as a copy, or after it, if only what it chose to copy is an object of theirs
    /// (see CR 616.1c).
    fn foreseen(self, s: &State<L>, t: &GameTable, slot: L::Slot) -> Result<Foreseen<L>, Full> {
        let entry = played(s, slot, self.face);
        let named = replacement::foreseen_named_copy(s, t, slot, entry, None)?;
        let mut found = Foreseen {
            values: named.as_ref().map(|named| named.values),
            order_before: named.as_ref().is_some_and(|named| named.asks_order),
            order_after: false,
        };
        let Some(copied) = self.copied else {
            return Ok(found);
        };
        let own = replacement::values_copied(s, t, slot, entry, (found.values, copied))?;
        let Some(own) = own else {
            return Ok(found);
        };
        found.values = Some(own);
        if named.is_none()
            && let Some(after) = replacement::foreseen_named_copy(s, t, slot, entry, Some(own))?
        {
            found.values = Some(after.values);
            found.order_after = after.asks_order;
        }
        Ok(found)
    }

    /// The question what the land in `slot` enters as a copy of, if it asks one: its own, or that
    /// of the card an effect has it copy.
    fn copy_question(
        self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
    ) -> Result<Option<Decision<L>>, Full> {
        let entry = played(s, slot, self.face);
        let named = replacement::foreseen_named_copy(s, t, slot, entry, None)?;
        replacement::copy_question(s, t, slot, entry, named.map(|named| named.values))
    }
}

/// What a land being played would copy ([`Asked::foreseen`]).
struct Foreseen<L: Layout> {
    values: Option<Copiable<L>>,
    order_before: bool,
    order_after: bool,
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
    let entry = played(s, slot, asked.face);
    let player = land_player(s, slot);
    if !asked.pay_life
        && asked.copied.is_none()
        && chooses_only(s, t, slot, entry)?
        && let Some(life) = life_to_ask(s, t, player, slot, entry)?
    {
        s.ask(Pending::EnterPayingLife {
            slot,
            face: asked.face,
            life,
            chosen: Some(chosen),
        });
        return Ok(());
    }
    let answers = EntryAnswers {
        chosen: Some(chosen),
        ..EntryAnswers::default()
    };
    ask_counters_or_enter(s, t, sink, slot, asked, answers)
}

/// Asks about the next additional counter the land being played enters with, as riot does
/// ([`replacement::counter_question`]), and puts it onto the battlefield once it has asked about
/// each. A land gets such an ability only as a copy, or where a card grants it.
#[cold]
#[inline(never)]
pub(crate) fn ask_counters_or_enter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    asked: Asked<L>,
    answers: EntryAnswers,
) -> Result<(), Full> {
    if !t.can(Capability::ChoosesAsEnters) {
        return enter_played(s, t, sink, slot, asked);
    }
    let copied = asked.values(s, t, slot)?;
    // One bit of `EntryAnswers::yes` records each answer.
    if (copied.is_some() || t.can(Capability::GrantsEntryChoice))
        && u32::from(answers.asked) < u8::BITS
        && counter_question(s, t, slot, asked, answers.asked)?.is_some()
    {
        s.ask(Pending::EnterChoosing {
            slot,
            face: asked.face,
            page: 0,
            pay_life: asked.pay_life,
            copied: asked.copied,
            counters: Some(answers),
        });
        return Ok(());
    }
    enter_answered(s, t, sink, slot, asked, answers)
}

/// The `n`th question about an additional counter of the land being played in `slot`.
fn counter_question<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    asked: Asked<L>,
    n: u8,
) -> Result<Option<Decision<L>>, Full> {
    let copied = asked.values(s, t, slot)?;
    let entry = played(s, slot, asked.face);
    replacement::counter_question(s, t, slot, entry, copied, n)
}

/// Applies the answer `chosen`, the option picked and its position, to
/// [`Pending::EnterChoosing`]: the answer about an additional counter where `counters` are being
/// asked about, and otherwise the value on page `page` of the catalog, or "another card", which
/// opens the next page.
pub(crate) fn answer_choosing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    (page, counters): (u8, Option<EntryAnswers>),
    asked: Asked<L>,
    (picked, c): (Option<Opt<L>>, Choice),
) -> Result<(), Full> {
    if let Some(mut answers) = counters {
        if picked == Some(Opt::Yes) {
            answers.yes |= 1 << answers.asked;
        }
        answers.asked += 1;
        return ask_counters_or_enter(s, t, sink, slot, asked, answers);
    }
    // "Another card" on a page with a later one opens that page.
    let (_, more) = choosing_page(s, t, slot, (page, None), asked)?;
    if more && picked == Some(Opt::Number(L::Count::from(ANOTHER))) {
        s.ask(Pending::EnterChoosing {
            slot,
            face: asked.face,
            page: page + 1,
            pay_life: asked.pay_life,
            copied: asked.copied,
            counters: None,
        });
        return Ok(());
    }
    match c {
        Choice::Index(i) => {
            let i = u8::try_from(i).map_err(|_| Full::here())?;
            enter_chosen(s, t, sink, slot, (page, i), asked)
        }
        Choice::Number(_) => Err(Full::here()),
    }
}

/// Puts the land being played onto the battlefield with what its controller chose: the card it
/// copies, the value, and the additional counters. Its entering asks the same questions again, of
/// the same candidates and in the same order: the order of the effects that have it enter as a
/// copy, answered with the first; what to copy; then the value page by page, where each page
/// passed over was answered with its last option, "another card", and the last with this answer;
/// then each counter.
#[cold]
#[inline(never)]
fn enter_answered<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    asked: Asked<L>,
    answers: EntryAnswers,
) -> Result<(), Full> {
    let mut record: L::Queue<L::Index, ANSWERS> = Default::default();
    let found = asked.foreseen(s, t, slot)?;
    if found.order_before {
        record.push(index::<L>(0))?;
    }
    if let Some(d) = asked.copy_question(s, t, slot)?
        && asks(s, &d)
    {
        let copies = |c: Choice| d.candidates.option(c) == asked.copied.map(Opt::Object);
        let position = (0..d.len())
            .position(|i| copies(Choice::at(i)))
            .unwrap_or(0);
        record.push(index::<L>(position))?;
    }
    if found.order_after {
        record.push(index::<L>(0))?;
    }
    if let Some((page, picked)) = answers.chosen {
        for _ in 0..page {
            record.push(index::<L>(catalog::PAGE))?;
        }
        record.push(index::<L>(picked.into()))?;
    }
    for n in 0..answers.asked {
        // Yes is the first option, and no the second.
        record.push(index::<L>(usize::from(answers.yes & (1 << n) == 0)))?;
    }
    if record.as_slice().is_empty() {
        return enter_played(s, t, sink, slot, asked);
    }
    let done = (sink.asking.begin(record.as_slice(), false))
        .and_then(|()| enter_played(s, t, sink, slot, asked));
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
    asked: Asked<L>,
) -> Result<(), Full> {
    let asked = Asked {
        copied: None,
        ..asked
    };
    if t.can(Capability::ChoosesAsEnters) {
        // What it copies comes first, since the other questions are the copied card's (see
        // CR 616.1c). With no card to copy there is no question.
        if let Some(d) = asked.copy_question(s, t, slot)?
            && d.len() > 1
        {
            s.ask(Pending::EnterCopying {
                slot,
                face: asked.face,
                pay_life: asked.pay_life,
            });
            return Ok(());
        }
        return enter_as(s, t, sink, slot, asked);
    }
    choose_or_enter(s, t, sink, slot, asked)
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
    face: FaceIx,
) -> Result<Decision<L>, Full> {
    let d = Asked::new(face).copy_question(s, t, slot)?;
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
    let entry = played(s, slot, asked.face);
    let Some((cost, may)) = replacement::cost_to_enter(s, t, slot, entry, copied)? else {
        return Ok(false);
    };
    if replacement::payable_with(s, t, land_player(s, slot), (slot, &[]), cost, 0).is_none() {
        decline(s, t, sink, slot, asked.face)?;
        return Ok(true);
    }
    s.ask(Pending::EnterPaying {
        slot,
        face: asked.face,
        pay_life: asked.pay_life,
        picked: (!may).then_some(Bitboard::EMPTY),
        copied: asked.copied,
    });
    Ok(true)
}

/// The question of [`Pending::EnterPaying`]: while `picked` is `None`, whether to pay the cost
/// the land in `slot` enters only if paid; then the next object to pay it with.
#[cold]
#[inline(never)]
pub(crate) fn paying_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    asked: Asked<L>,
    picked: Option<Bitboard<L::Slot>>,
) -> Result<Decision<L>, Full> {
    let player = land_player(s, slot);
    let copied = asked.values(s, t, slot)?;
    let entry = played(s, slot, asked.face);
    let (cost, _) = replacement::cost_to_enter(s, t, slot, entry, copied)?
        .expect("a land that enters only if paid");
    let able =
        replacement::payable_with(s, t, player, (slot, &[]), cost, 0).unwrap_or(Bitboard::EMPTY);
    match picked {
        None => replacement::whether_to_enter(player, cost, able),
        Some(picked) => Ok(replacement::pick_to_enter(s, player, cost, able, picked, 0)),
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
    let player = land_player(s, slot);
    let copied = asked.values(s, t, slot)?;
    let entry = played(s, slot, asked.face);
    let (cost, _) = replacement::cost_to_enter(s, t, slot, entry, copied)?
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
        return decline(s, t, sink, slot, asked.face);
    };
    if !replacement::enough_to_enter::<L>(cost, picked, 0) {
        s.ask(Pending::EnterPaying {
            slot,
            face: asked.face,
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
pub(super) fn choose_or_enter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    asked: Asked<L>,
) -> Result<(), Full> {
    let copied = asked.values(s, t, slot)?;
    let entry = played(s, slot, asked.face);
    let chooses = replacement::chosen_to_enter(s, t, slot, entry, copied)?.is_some()
        || (t.can(Capability::ReadAhead)
            && saga::played_land_chapter(s, t, (slot, land_player(s, slot)), entry, copied)?
                .is_some())
        || (t.can(Capability::ChoosesAsEnters)
            && t.can(Capability::PlayerCounters)
            && replacement::tapped_for_counters_question(s, t, slot, entry, copied)?.is_some());
    if chooses {
        s.ask(Pending::EnterChoosing {
            slot,
            face: asked.face,
            page: 0,
            pay_life: asked.pay_life,
            copied: asked.copied,
            counters: None,
        });
        return Ok(());
    }
    ask_counters_or_enter(s, t, sink, slot, asked, EntryAnswers::default())
}

/// The question of [`Pending::EnterChoosing`]: page `page` of the catalog the land being played
/// in `slot` chooses a value of as it enters, and whether a later page follows it
/// ([`catalog::entering_page`]); or for a land that chooses no value, the chapter it starts on
/// ([`saga::played_land_chapter`]). Where `counters` are being asked about, the question of the
/// next one.
///
/// Out of line: only a game with a land that chooses as it enters asks it.
#[inline(never)]
pub(crate) fn choosing_page<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (page, counters): (u8, Option<EntryAnswers>),
    asked: Asked<L>,
) -> Result<(Decision<L>, bool), Full> {
    if let Some(answers) = counters {
        let d = counter_question(s, t, slot, asked, answers.asked)?;
        return Ok((d.expect("a counter the land enters with"), false));
    }
    let copied = asked.values(s, t, slot)?;
    let (player, entry) = (land_player(s, slot), played(s, slot, asked.face));
    let Some(chosen) = replacement::chosen_to_enter(s, t, slot, entry, copied)? else {
        if let Some(d) = replacement::tapped_for_counters_question(s, t, slot, entry, copied)? {
            return Ok((d, false));
        }
        let d = saga::played_land_chapter(s, t, (slot, player), entry, copied)?;
        return Ok((d.expect("a land that chooses as it enters"), false));
    };
    let start = usize::from(page) * catalog::PAGE;
    catalog::entering_page(t, player, chosen, slot, start)
}
