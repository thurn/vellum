//! The monarch, the initiative, the city’s blessing and an enduring story. The
//! initiative makes its holder venture into Undercity (`game::dungeon`).
//!
//! Their triggered abilities are those of the definitions the game table indexes for them
//! (`vellum_kernel`'s `GameTable::designation_card`), which trigger matching fires for each
//! designation's holder (`stack::trigger`).
//!
//! Implements: CR 702.131a, CR 702.131b, CR 702.195a, CR 726.1, CR 726.2, CR 727.1, CR 727.2, CR 727.5

use vellum_card::{
    Keywords, PlayerDesignation, PlayerRules, Players, Subtype, Supertypes, Types, Zone,
};

use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::continuous::rule_change::player_rule_any;
use crate::stack::trigger;

use crate::PlayerSet;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Derived, State};
use crate::table::{Capability, GameTable};

/// `player` takes `designation`: they become the monarch or take the initiative, from
/// whoever held it, and what waits for a player to take it triggers. That is so of a player who
/// already had the initiative, but nothing happens to one who was the monarch already (see
/// CR 603.2e).
///
/// [CR 726.1](https://yawgatog.com/resources/magic-rules/#R7261): "There is no monarch in a
/// game until an effect instructs a player to become the monarch."
///
/// [CR 727.5](https://yawgatog.com/resources/magic-rules/#R7275): "If the player who
/// currently has the initiative is instructed to take the initiative, this causes the last
/// triggered ability in 727.2 to trigger but does not create a second initiative
/// designation."
///
/// A player who can't become the monarch doesn't, whoever instructs it, combat damage to the
/// monarch included (see [CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012)): "When a
/// rule or effect allows or directs something to happen, and another effect states that it
/// can't happen, the “can't” effect takes precedence."
#[cold]
#[inline(never)]
pub fn take<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    designation: PlayerDesignation,
) -> Result<(), Full> {
    debug_assert!(game.table.can(Capability::PlayerMarks));
    if designation == PlayerDesignation::Monarch
        && player_rule_any(
            game.state,
            game.table,
            player,
            PlayerRules::CANT_BECOME_MONARCH,
        )
    {
        return Ok(());
    }
    if let Some(e) = game.state.take_designation(player, designation) {
        if designation == PlayerDesignation::Monarch {
            game.state.crown_moved(game.table);
        }
        // What lasted for as long as another player was the monarch has ended.
        layers::refresh(game.state, game.table, game.sink)?;
        game.settle(e)?;
    }
    Ok(())
}

/// [`Effect::TakeDesignation`](vellum_card::Effect::TakeDesignation): "[player] becomes the
/// monarch", "[player] takes the initiative". Of several players, each in turn order, so the
/// last holds it ([CR 727.1](https://yawgatog.com/resources/magic-rules/#R7271)): "There is
/// no initiative in a game until an effect instructs a player to take the initiative." A
/// designation is no object the instructions after can name, so the outcome is nothing.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    designation: PlayerDesignation,
) -> Result<Outcome<L>, Full> {
    for player in run.in_turn_order(players) {
        take(run.game(), player, designation)?;
    }
    Ok(Outcome::NOTHING)
}

/// Whether there is a player among `players` and every one holds `designation`.
pub(crate) fn hold<L: Layout>(
    s: &State<L>,
    players: PlayerSet,
    designation: PlayerDesignation,
) -> bool {
    !players.is_empty()
        && players
            .in_seat_order()
            .all(|p| s.holds_designation(p, designation))
}

/// Checks permanent ascend and storied after a change that may have affected the battlefield.
/// Every game with a card of either keeps player marks, so a game that keeps none makes one test
/// here, as it did when ascend was the only one.
#[inline]
pub(crate) fn check_permanents<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if t.can(Capability::PlayerMarks) && t.can_either(Capability::Ascend, Capability::Storied) {
        check_marks(s, t, sink)?;
    }
    Ok(())
}

/// Gives the city's blessing and an enduring story to every player who now meets the condition
/// of each. The layers have applied, so this reads effective controllers, types and abilities.
#[cold]
#[inline(never)]
fn check_marks<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<(), Full> {
    // With a designation, a continuous effect may let a player get another too.
    loop {
        let mut blessed = PlayerSet::default();
        if t.can(Capability::Ascend) {
            blessed = ascending(s);
        }
        let mut storied = PlayerSet::default();
        if t.can(Capability::Storied) {
            storied = telling(s, t);
        }
        if blessed.is_empty() && storied.is_empty() {
            return Ok(());
        }
        grant(s, t, sink, blessed, storied)?;
    }
}

/// The players who get the city's blessing from a permanent they control.
///
/// [CR 702.131b](https://yawgatog.com/resources/magic-rules/#R702131b):
/// "Any time you control ten or more permanents and you don’t have the city’s blessing, you
/// get the city’s blessing for the rest of the game." Stacked tokens each count as a permanent.
fn ascending<L: Layout>(s: &State<L>) -> PlayerSet {
    let battlefield = s.in_zone(Zone::Battlefield);
    if !s.has_stacks() && battlefield.one_per_stack().count() < 10 {
        return PlayerSet::default();
    }
    let any = |_: &Derived<L>| true;
    eligible(
        s,
        PlayerDesignation::CitysBlessing,
        Keywords::ASCEND,
        10,
        &any,
    )
}

/// The players who get an enduring story from a permanent they control.
///
/// [CR 702.195a](https://yawgatog.com/resources/magic-rules/#R702195a): "Storied is a static
/// ability. It means “Any time you control three or more permanents that are artifacts, Sagas,
/// and/or legendary and you don’t have an enduring story, you have an enduring story for the
/// rest of the game.”" A permanent that is more than one of those counts once.
fn telling<L: Layout>(s: &State<L>, t: &GameTable) -> PlayerSet {
    let saga = t.subtypes().has(Subtype::Saga);
    let counts = |d: &Derived<L>| {
        d.types.contains(Types::ARTIFACT)
            || d.supertypes.contains(Supertypes::LEGENDARY)
            || saga.of(d.subtypes)
    };
    eligible(
        s,
        PlayerDesignation::EnduringStory,
        Keywords::STORIED,
        3,
        &counts,
    )
}

/// The players without `designation` who control a permanent with `keyword` and at least
/// `needed` permanents that `counts` accepts.
fn eligible<L: Layout>(
    s: &State<L>,
    designation: PlayerDesignation,
    keyword: Keywords,
    needed: u64,
    counts: &dyn Fn(&Derived<L>) -> bool,
) -> PlayerSet {
    if s.all_hold(designation) {
        return PlayerSet::default();
    }
    // Few permanents have the keyword, and most of those are of a player with the designation, so
    // this one pass comes before any player's permanents are counted.
    let mut having = PlayerSet::default();
    for (_, d) in s.permanents_with_derived() {
        if d.keywords.contains(keyword) {
            having.insert(d.controller);
        }
    }
    let battlefield = s.in_zone(Zone::Battlefield);
    having.filter(|p| {
        !s.holds_designation(p, designation)
            && s.each_token(controlled(s, battlefield, p).filter(|slot| counts(s.derived(slot))))
                .count()
                >= needed
    })
}

/// [CR 702.131a](https://yawgatog.com/resources/magic-rules/#R702131a):
/// "If you control ten or more permanents and you don’t have the city’s blessing, you get
/// the city’s blessing for the rest of the game." The spell checks as it resolves.
#[cold]
#[inline(never)]
pub(crate) fn check_spell_ascend<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<(), Full> {
    let battlefield = s.in_zone(Zone::Battlefield);
    if !s.holds_designation(player, PlayerDesignation::CitysBlessing)
        && (s.has_stacks() || battlefield.one_per_stack().count() >= 10)
        && s.each_token(controlled(s, battlefield, player)).count() >= 10
    {
        grant(s, t, sink, PlayerSet::only(player), PlayerSet::default())?;
        check_permanents(s, t, sink)?;
    }
    Ok(())
}

fn controlled<L: Layout>(
    s: &State<L>,
    battlefield: Bitboard<L::Slot>,
    player: Seat,
) -> Bitboard<L::Slot> {
    battlefield.filter(|slot| s.derived(slot).controller == player)
}

/// The players in `blessed` get the city's blessing and those in `storied` an enduring story.
///
/// See CR 702.131d: "After a player gets the city’s blessing, continuous effects are reapplied
/// before the game checks to see if the game state or preceding events have matched any
/// trigger conditions." See CR 702.195c, which says the same of an enduring story.
fn grant<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    blessed: PlayerSet,
    storied: PlayerSet,
) -> Result<(), Full> {
    let taken = [
        (PlayerDesignation::CitysBlessing, blessed),
        (PlayerDesignation::EnduringStory, storied),
    ]
    .map(|(designation, players)| {
        Seat::ALL.map(|player| {
            (players.contains(player))
                .then(|| s.take_designation(player, designation))
                .flatten()
        })
    });
    layers::refresh(s, t, sink)?;
    for event in taken.into_iter().flatten().flatten() {
        trigger::match_event(s, t, &event)?;
        sink.push(event);
    }
    Ok(())
}

/// The players in `leaving` lose a game that ends as they do: each designation one of them
/// holds passes on as they leave (`vellum_kernel`'s `State::designations_leave`), and the sink
/// hears who took it. A game with no designation held writes nothing. The game is over, so
/// nothing is left to trigger on the events.
pub(crate) fn leave<L: Layout>(s: &mut State<L>, sink: &mut Sink<L>, leaving: PlayerSet) {
    for e in s
        .designations_leave(leaving, PlayerSet::NOBODY)
        .into_iter()
        .flatten()
    {
        sink.push(e);
    }
}

/// The players in `leaving` leave a game that goes on without them (`game::leave`): each
/// designation one of them holds passes on, as [`leave`] passes it, and what waits for a player to
/// take it triggers for the player who does.
#[cold]
#[inline(never)]
pub(crate) fn pass_on<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    leaving: PlayerSet,
) -> Result<(), Full> {
    let mut uncrownable = PlayerSet::NOBODY;
    for other in s.players().in_seat_order() {
        if player_rule_any(s, t, other, PlayerRules::CANT_BECOME_MONARCH) {
            uncrownable.insert(other);
        }
    }
    let taken = s.designations_leave(leaving, uncrownable);
    if taken.iter().any(Option::is_some) {
        s.crown_moved(t);
    }
    // What lasted for as long as a player who leaves was the monarch has ended.
    layers::refresh(s, t, sink)?;
    for e in taken.into_iter().flatten() {
        trigger::match_event(s, t, &e)?;
        sink.push(e);
    }
    Ok(())
}

/// The definition of `designation`'s abilities, as a state of layout `L` stores it, if the
/// game has it and a player holds the designation: its holder, who controls its abilities
/// ([CR 726.2](https://yawgatog.com/resources/magic-rules/#R7262)): "These triggered
/// abilities have no source and are controlled by the player who was the monarch at the
/// time the abilities triggered." The initiative's are held the same way
/// ([CR 727.2](https://yawgatog.com/resources/magic-rules/#R7272)): "These triggered
/// abilities have no source and are controlled by the player who had the initiative at the
/// time the abilities triggered."
#[inline]
pub(crate) fn held<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    designation: PlayerDesignation,
) -> Option<(Seat, L::Card)> {
    Some((
        s.holder(designation)?,
        t.designation_card::<L>(designation)?,
    ))
}
