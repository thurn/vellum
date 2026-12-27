//! Clash ([CR 701.30]).
//!
//! [CR 701.30]: https://yawgatog.com/resources/magic-rules/#R70130

use vellum_card::{Act, Objects, Players, Prompt, Purpose, prompt};

use crate::PlayerSet;
use crate::actions::reveal::reveal;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::{Event, EventKind};
use crate::zone::Place;
use crate::zones::library::put_into;

/// [`KeywordEffect::Clash`](vellum_card::KeywordEffect::Clash) ([CR 701.30a]): "To clash, a
/// player reveals the top card of their library. That player may then put that card on the
/// bottom of their library."
///
/// The ability's controller clashes with one of `opponent`, chosen by them where there is more
/// than one ([CR 701.30b]): "“Clash with an opponent” means “Choose an opponent. You and that
/// opponent each clash.”" Both reveal their top cards at once, then each, in APNAP order,
/// chooses whether their card stays on top ([`Purpose::TopOrBottom`], a yes for the top), and
/// then the cards go to the bottom together ([CR 701.30c]): "Each clashing player reveals the
/// top card of their library at the same time. Then those players decide in APNAP order (see
/// rule 101.4) where to put those cards, then those cards move at the same time."
///
/// The controller wins ([CR 701.30d]): "A player wins a clash if that player revealed a card
/// with a higher mana value than all other cards revealed in that clash." A player with an
/// empty library reveals nothing, so any card the other reveals is higher. The outcome did
/// something when the controller won, which [`vellum_card::Condition::WonClash`] reads, and it
/// names the opponent for [`Players::ClashOpponent`]. "Those" objects stay the ones an instruction
/// before the clash acted on: "Create two 1/1 green Elf Warrior creature tokens. Clash with an
/// opponent. If you win, those creatures gain deathtouch until end of turn."
///
/// [CR 701.30a]: https://yawgatog.com/resources/magic-rules/#R70130a
/// [CR 701.30b]: https://yawgatog.com/resources/magic-rules/#R70130b
/// [CR 701.30c]: https://yawgatog.com/resources/magic-rules/#R70130c
/// [CR 701.30d]: https://yawgatog.com/resources/magic-rules/#R70130d
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    opponent: Players,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let Some(opponent) = choices::choose_opponent(run, you, opponent)? else {
        return Ok(Outcome::NOTHING);
    };
    let clashing = run
        .state()
        .players_in_turn_order(PlayerSet::of([you, opponent]));
    // Each clashing player's revealed card, the controller's first.
    let mut revealed: [(Seat, Option<L::Slot>); 2] = [(you, None), (opponent, None)];
    for entry in &mut revealed {
        let top = run.state().library(entry.0).last().copied();
        if let Some(slot) = top {
            reveal(run.game(), entry.0, slot);
        }
        entry.1 = top;
    }
    let mut bottom = Bitboard::EMPTY;
    let top_or_bottom =
        Prompt::new(Purpose::TopOrBottom).places(prompt::Place::Top, prompt::Place::Bottom);
    for player in clashing {
        let Some(slot) = revealed.iter().find(|r| r.0 == player).and_then(|r| r.1) else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let top = choices::yes_no(
            game,
            resolution,
            player,
            top_or_bottom,
            Bitboard::single(slot),
        )?;
        game.sink.note(Event::TopOrBottom {
            player,
            from_top: top.then_some(1),
        });
        if !top {
            bottom.insert(slot);
        }
    }
    for (owner, slot) in revealed {
        if let Some(slot) = slot
            && bottom.contains(slot)
        {
            let game = run.game();
            let card = game.state.object_ref(slot);
            put_into(game, owner, card, Place::Bottom)?;
        }
    }
    let those = run.scene().objects(Objects::Those);
    let game = run.game();
    let value = |slot: Option<L::Slot>| slot.map(|slot| game.state.mana_value(game.table, slot));
    // No card revealed is `None`, which is less than any mana value.
    let (mine, theirs) = (value(revealed[0].1), value(revealed[1].1));
    let won = mine > theirs;
    if game.table.listens_anywhere().hears(EventKind::Acted) {
        clashed(game, [(you, won), (opponent, theirs > mine)])?;
    }
    Ok(Outcome {
        players: PlayerSet::only(opponent),
        ..Outcome::of(those, u32::from(won))?
    })
}

/// Raises [`Act::Clashes`] for each player who clashed, with 1 as its amount if they won and 0 if
/// they didn't, and [`Act::WinsClash`] for the one who won. The triggered abilities wait until the
/// spell or ability that said to clash has resolved (see [CR 603.3]): "Once an ability has
/// triggered, its controller puts it on the stack as an object that's not a card the next time a
/// player would receive priority." Its caller tests first that a card of the game listens for acts.
///
/// [CR 603.3]: https://yawgatog.com/resources/magic-rules/#R6033
#[cold]
#[inline(never)]
fn clashed<L: Layout>(game: &mut Game<'_, L>, clashed: [(Seat, bool); 2]) -> Result<(), Full> {
    use crate::stack::trigger::{player_acted, player_acted_amount};
    let (s, t) = (&mut *game.state, game.table);
    for (player, won) in clashed {
        player_acted_amount(s, t, player, Act::Clashes, L::Count::from(u8::from(won)))?;
        if won {
            player_acted(s, t, player, Act::WinsClash)?;
        }
    }
    Ok(())
}
