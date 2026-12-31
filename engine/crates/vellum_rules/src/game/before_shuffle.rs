//! Exiling cards a player drafted before the game begins, as Arcane Savant says
//! ([`vellum_card::Drafting::ExileBeforeShuffle`]).
//!
//! The players are asked in turn order from the starting player, once the companions are revealed
//! and the commanders' colors are chosen: about each card of their deck that says so, and again
//! for each further copy of it as long as they revealed the one before. A card is not offered when
//! too few cards are left to exile. The players' libraries are shuffled already (see CR 103.3), and
//! nobody has seen their order, so asking now tells a player no more than asking before would. The
//! card revealed stays in its library, which is shuffled again so that nobody knows where it is.
//!
//! The cards exiled remember the card they were exiled for
//! ([`vellum_kernel::Memo::ExiledBeforeShuffle`]), which the ability linked to this one reads
//! ([`vellum_card::Filter::ExiledWithCardsNamed`]).
//!
//! Implements: none. Asks what an ability offers before the shuffle (see CR 103.3, see CR 607.2).

use vellum_card::{Prompt, Purpose};
use vellum_kernel::UnsignedNumber as _;

use crate::actions::reveal;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Reason, Sink};
use crate::state::{BeforeShuffle, Memo, Pending, State, Zone};
use crate::table::GameTable;

use super::start;

/// Asks the first player in turn order from the starting player who may exile drafted cards, or
/// deals the opening hands when there is none. A game whose players did not draft asks no one, and
/// neither does a subgame, which no card enters from outside. A restarted game begins as any game
/// does, so it asks again about the drafted cards still outside it (see CR 728.1).
pub(crate) fn ask_or_deal<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if s.players().in_seat_order().any(|p| t.has_draft_notes(p)) {
        for player in start::turn_order(s) {
            if ask_after(s, t, player, None) {
                return Ok(());
            }
        }
    }
    start::deal(s, t, sink)
}

/// Asks `player` about the next card of their deck after `after`, and returns whether there is one.
fn ask_after<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    after: Option<L::Card>,
) -> bool {
    let next = s.exiler_before_shuffle(t, player, after);
    if let Some((card, copies)) = next {
        s.ask(Pending::ExileBeforeShuffle {
            player,
            card,
            asks: BeforeShuffle::Reveal { copies },
        });
    }
    next.is_some()
}

/// The question that is open: whether to reveal the card, or which card to exile next, by its
/// place in the player's sideboard list, with `Done` once enough are chosen.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (player, card, asks): (Seat, L::Card, BeforeShuffle),
) -> Result<Decision<L>, Full> {
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let BeforeShuffle::Exile { picked, .. } = asks else {
        options.push(Opt::Yes)?;
        options.push(Opt::No)?;
        let prompt = Prompt::new(Purpose::May);
        return Ok(Decision::options(
            player,
            DecisionKind::YesNo,
            options,
            prompt,
        ));
    };
    let (_, least, or_more) = t.exiles_before_shuffle(card).expect("the card that asks");
    let open = s.exilable_before_shuffle(t, player, card) & !picked;
    for index in (0..16u8).filter(|&index| open & 1 << index != 0) {
        options.push(Opt::Number(L::Count::from(index)))?;
    }
    let enough = picked.count_ones() >= u32::from(least);
    if enough {
        options.push(Opt::Done)?;
    }
    let most = if or_more {
        open.count_ones()
    } else {
        u32::from(least) - picked.count_ones()
    };
    let kind = if enough {
        DecisionKind::ChooseUpTo
    } else {
        DecisionKind::ChooseObject
    };
    // They are cards outside the game with no object to show, as a wish's are, so they are listed by
    // name in the same way.
    let prompt = Prompt::new(Purpose::Wish).most(u16::try_from(most).unwrap_or(u16::MAX));
    Ok(Decision::options(player, kind, options, prompt))
}

/// Records the answer and goes on: to the cards to exile once the card is revealed, to its next
/// copy, to the next card or player, and at last to the opening hands. A player who declines a card
/// is not asked about its other copies, and a player leaving the game answers with `None`, which
/// declines everything.
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (player, card, asks): (Seat, L::Card, BeforeShuffle),
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let (_, least, or_more) = t.exiles_before_shuffle(card).expect("the card that asks");
    let (copies, picked, done) = match (asks, option) {
        (BeforeShuffle::Reveal { copies }, Some(Opt::Yes)) => {
            // In a position that the search made up, the library may have no copy to show.
            let shown =
                (s.library(player).iter().copied()).find(|&slot| s.card_behind(slot) == Some(card));
            if let Some(slot) = shown {
                reveal::reveal(&mut crate::game::Game::new(s, t, sink), player, slot);
            }
            (copies.saturating_sub(1), 0, false)
        }
        (BeforeShuffle::Exile { copies, picked }, Some(Opt::Number(index))) => {
            (copies, picked | 1 << index.to_u8_saturating(), false)
        }
        (BeforeShuffle::Exile { copies, picked }, Some(Opt::Done)) => (copies, picked, true),
        _ => return next(s, t, sink, player, option.map(|_| card)),
    };
    let every = s.exilable_before_shuffle(t, player, card);
    let least = u32::from(least);
    // With no more cards than it takes there is nothing to choose.
    let forced = (every.count_ones() == least).then_some(every);
    let whole = done || picked.count_ones() == least && !or_more || picked == every;
    let Some(exiled) = forced.or(whole.then_some(picked)) else {
        s.ask(Pending::ExileBeforeShuffle {
            player,
            card,
            asks: BeforeShuffle::Exile { copies, picked },
        });
        return Ok(());
    };
    for index in (0..16u8).filter(|&index| exiled & 1 << index != 0) {
        let slot = (s.prepare_sideboard_card(t, player, index)?)
            .expect("a card offered is an available sideboard occurrence");
        event::move_one(s, t, sink, slot, Zone::Exile, Reason::Exile)?;
        s.remember(slot, Memo::ExiledBeforeShuffle(card))?;
    }
    s.shuffle_library(player)?;
    if copies > 0 && s.exilable_before_shuffle(t, player, card) != 0 {
        s.ask(Pending::ExileBeforeShuffle {
            player,
            card,
            asks: BeforeShuffle::Reveal { copies },
        });
        return Ok(());
    }
    next(s, t, sink, player, Some(card))
}

/// Asks `player` about the cards of their deck after `after`, then each later player, and deals the
/// opening hands once nobody is left. `after` is none for a player who is leaving.
fn next<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    after: Option<L::Card>,
) -> Result<(), Full> {
    if after.is_some() && ask_after(s, t, player, after) {
        return Ok(());
    }
    for later in start::turn_order(s).skip_while(|&p| p != player).skip(1) {
        if ask_after(s, t, later, None) {
            return Ok(());
        }
    }
    s.settle_question();
    start::deal(s, t, sink)
}
