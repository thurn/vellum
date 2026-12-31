//! Paying for sticker kicker: once a spell is kicked, "you get a ticket counter and you may put a
//! sticker on this spell" is part of its cost ([`CostPart::StickerKicker`], see [CR 702.33h]). The
//! sticker is asked for in the step that pays a part one choice at a time ([`CastStep::Objects`]),
//! once for each sticker kicker paid, so a sticker bought with the ticket of one is on the spell
//! before the next. Where the words of a name sticker go is a second question of the same step (see
//! CR 123.6b), which its caster answers as the spell's controller. The mana was paid already, so the spell has its stickers as it becomes cast.
//!
//! Implements: CR 702.33h
//!
//! [CR 702.33h]: https://yawgatog.com/resources/magic-rules/#R70233h

use vellum_card::{Prompt, Purpose, StickerDef, StickerId, StickerKind, StickerSpec};

use super::{
    Bitboard, CastStep, Casting, CostPart, CounterKind, Decision, DecisionKind, Full, Game,
    GameTable, Layout, OPTIONS, Opt, Paid, PayingObjects, Pending, Queue as _, Sink, StackEntry,
    State, escalate, itself, part_paid, pay, step, top,
};
use crate::continuous::rule_change::cant_get_counters;
use crate::ids::Seat;
use crate::zones::{counters, stickers};
use vellum_kernel::UnsignedNumber as _;

/// What [`PayingObjects::left`] says while the caster chooses a sticker.
const STICKER: u8 = 1;
/// What it says while they choose where the words of the name sticker just put on the spell go.
const POSITION: u8 = 2;

/// Whether the casting `c` is asking which sticker to put on the spell, or where its words go.
pub(super) fn asks<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> bool {
    let CastStep::Objects(paying) = c.step else {
        return false;
    };
    matches!(
        part_paid(s, t, entry, c, paying.part),
        Some(Paid::Part(CostPart::StickerKicker))
    )
}

/// Whether `player` can get the ticket counter, without which the cost can't be paid (see
/// [CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub(super) fn payable<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    !cant_get_counters(s, t, player, CounterKind::Ticket)
}

/// The stickers that the caster may put on the spell being cast: none on one they don't own (see
/// [CR 123.3b]): "A player can’t put a sticker on an object that they don’t own."
///
/// [CR 123.3b]: https://yawgatog.com/resources/magic-rules/#R1233b
fn offered<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Vec<(StickerId, StickerDef)> {
    if !s.has_sheets() || s.object(itself(top(s))).owner() != Some(c.player) {
        return Vec::new();
    }
    stickers::legal(s, t, c.player, &StickerSpec::ANY, None)
}

/// Pays the part at `index` ([CR 702.33h]): "you get a ticket counter and you may put a sticker on
/// this spell." Its caster is asked for a sticker if they may put one on the spell. Returns whether
/// it asked.
///
/// [CR 702.33h]: https://yawgatog.com/resources/magic-rules/#R70233h
#[cold]
#[inline(never)]
pub(super) fn pay_or_ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    index: u8,
) -> Result<bool, Full> {
    let (player, one) = (c.player, L::Count::from(1_u8));
    let game = &mut Game::new(s, t, sink);
    counters::give_player_counters(game, player, player, CounterKind::Ticket, one)?;
    if offered(s, t, &c).is_empty() {
        return Ok(false);
    }
    c.step = CastStep::Objects(PayingObjects::start(index, STICKER));
    s.ask(Pending::Casting(c));
    Ok(true)
}

/// The question of which sticker to put on the spell, or none, or of where its words go.
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let spell = itself(top(s));
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let prompt = if step(c).left == POSITION {
        for position in 0..stickers::positions(s, t, spell) {
            list.push(Opt::Number(L::Count::from(position)))?;
        }
        Prompt::new(Purpose::NamePosition)
    } else {
        for option in stickers::options(&offered(s, t, c)) {
            list.push(Opt::Number(L::Count::from(option)))?;
        }
        stickers::prompt(s, c.player, &StickerSpec::ANY, None, false)
    };
    let about = Bitboard::single(spell);
    Ok(Decision::options(c.player, DecisionKind::Mode, list, prompt).about(about))
}

/// Puts the sticker chosen on the spell, for its ticket cost, or the words of a name sticker in their
/// place, and pays the parts after this one once nothing is left to ask.
#[cold]
#[inline(never)]
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let Some(Opt::Number(chosen)) = option else {
        unreachable!("a sticker, or none, or a place for its words");
    };
    let chosen = chosen.to_u8_saturating();
    let (index, spell) = (step(&c).part, itself(top(s)));
    let placed = if step(&c).left == POSITION {
        let newest = (s.stickers(spell).last())
            .expect("the name sticker just put on")
            .id;
        stickers::settle_position(&mut Game::new(s, t, sink), spell, newest, chosen)?;
        Some(StickerKind::Name)
    } else {
        let (card, offered) = (top(s).card(), offered(s, t, &c));
        let (game, on) = (&mut Game::new(s, t, sink), (c.player, spell));
        let placed = stickers::put(game, card, on, &offered, chosen, true)?;
        if let Some((id, StickerKind::Name)) = placed {
            // A face-down spell has no name, so the words have one place.
            if stickers::positions(s, t, spell) <= 1 {
                stickers::settle_position(&mut Game::new(s, t, sink), spell, id, 0)?;
                stickers::announce(
                    &mut Game::new(s, t, sink),
                    c.player,
                    spell,
                    StickerKind::Name,
                )?;
                return pay(s, t, sink, c, escalate::after(index));
            }
            c.step = CastStep::Objects(PayingObjects::start(index, POSITION));
            s.ask(Pending::Casting(c));
            return Ok(());
        }
        placed.map(|(_, kind)| kind)
    };
    if let Some(kind) = placed {
        stickers::announce(&mut Game::new(s, t, sink), c.player, spell, kind)?;
    }
    pay(s, t, sink, c, escalate::after(index))
}
