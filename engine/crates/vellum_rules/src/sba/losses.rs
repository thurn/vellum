//! Losses checked before priority.
//!
//! Implements: none. Checks the state-based actions declared by the parent module.

pub(crate) use super::instead_of_losing::next_instruction;
use super::{Causes, end, instead_of_losing};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::continuous::{layers, rule_change::player_rule_any};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Table};
use crate::replacement;
use crate::replacement::event::{LossCause, Reason, ReplacementKind, Sink};
use crate::state::{CounterKind, RuleKind, State, Zone};
use crate::table::{Capability, GameTable};
use crate::zones;
use vellum_card::{Amount, PlayerRules, Prompt, Replaced, Rewrite, prompt::Purpose};

/// Ends the game if a player has lost.
///
/// [CR 704.5a](https://yawgatog.com/resources/magic-rules/#R7045a): "If a player has 0 or less
/// life, that player loses the game."
///
/// [CR 704.5b](https://yawgatog.com/resources/magic-rules/#R7045b): "If a player attempted to
/// draw a card from a library with no cards in it since the last time state-based actions were
/// checked, that player loses the game."
///
/// [CR 704.5c](https://yawgatog.com/resources/magic-rules/#R7045c): "If a player has ten or
/// more poison counters, that player loses the game." Only a game with a card that uses player
/// counters reads them.
///
/// Where a team shares its totals, each of its players has the team's life and poison counters on
/// their own record, so the same two tests find that the team has lost, whoever was dealt the
/// damage or given the counters. [CR 704.6a] says "if a team has 0 or less life, that team loses the
/// game", and [CR 704.6b] "if a team has fifteen or more poison counters, that team loses the
/// game", as [CR 810.8c] and [CR 810.8d] say too. The format says how many counters it takes.
///
/// [CR 704.6c](https://yawgatog.com/resources/magic-rules/#R7046c): "In a Commander game, a
/// player who's been dealt 21 or more combat damage by the same commander over the course of
/// the game loses the game." Only a format with commanders reads it. A player who has left the
/// game is no longer checked, though the damage dealt to them is kept.
///
/// [CR 104.4a](https://yawgatog.com/resources/magic-rules/#R1044a): "If all the players
/// remaining in a game lose simultaneously, the game is a draw."
///
/// [CR 704.6a]: https://yawgatog.com/resources/magic-rules/#R7046a
/// [CR 704.6b]: https://yawgatog.com/resources/magic-rules/#R7046b
/// [CR 810.8c]: https://yawgatog.com/resources/magic-rules/#R8108c
/// [CR 810.8d]: https://yawgatog.com/resources/magic-rules/#R8108d
pub(super) fn check_losses<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    let causes = reasons(s, t);
    if causes.iter().all(Option::is_none) {
        return Ok(false);
    }
    apply_losses(s, t, sink, causes)
}

/// Only copy the state for a possible loss while a source of replacements is present.
/// A prohibition can still prevent the loss (see CR 101.2).
pub(crate) fn may_ask<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    (s.has_next_losses()
        || (s.replacing()).is_some_and(|r| r.replaces(ReplacementKind::LosingGame)))
        && reasons(s, t).iter().any(Option::is_some)
}

pub(super) fn reasons<L: Layout>(s: &State<L>, t: &GameTable) -> Causes<L> {
    let losses = t.format().losses();
    let mut causes: Causes<L> = Table::filled(None);
    // Each player's cause is their own: the result is the same in any order.
    for player in s.players().in_seat_order() {
        // Several may hold at one check: life is named, then the others.
        causes[player.index()] = if s.player(player).life() <= L::Life::from(losses.life) {
            Some(LossCause::Life)
        } else {
            other_than_life(s, t, player)
        };
    }
    causes
}

/// Why `player` loses besides their life total: the library is named, then poison, then commander
/// damage.
#[inline]
fn other_than_life<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<LossCause<L>> {
    let losses = t.format().losses();
    if losses.empty_library && s.player(player).drew_from_empty() {
        Some(LossCause::Library)
    } else if t.can(Capability::PlayerCounters) && poisoned(s, player, losses.poison) {
        Some(LossCause::Poison)
    } else if let Some(most) = losses.commander_damage
        && State::<L>::KEEPS_COMMAND_ZONE
        && s.most_commander_damage(player) >= most
    {
        Some(LossCause::CommanderDamage)
    } else {
        None
    }
}

/// See [CR 101.2]: "the 'can't' effect takes precedence." A permanent may have
/// entered or left during the last resolution. Read the current rules before
/// applying any of the simultaneous losses. "You don't lose the game for having 0 or less life"
/// removes that reason alone, so a player it protects still loses for another.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[cold]
#[inline(never)]
fn apply_losses<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut causes: Causes<L>,
) -> Result<bool, Full> {
    let replaces = t.replaces_any().replaces(ReplacementKind::LosingGame);
    // What this performs is not found again, so a check that ends without a loss reports it.
    let mut acted = false;
    if replaces && t.can(Capability::BeforeStateActions) {
        layers::refresh(s, t, sink)?;
        acted = super::before_state_actions(s, t, sink)?.acted;
    }
    if !t.rules_of(RuleKind::Player).is_empty() {
        layers::refresh(s, t, sink)?;
        for player in s.players().in_seat_order() {
            if causes[player.index()] == Some(LossCause::Life)
                && has_rule(s, t, player, PlayerRules::DONT_LOSE_AT_ZERO_LIFE)
            {
                causes[player.index()] = other_than_life(s, t, player);
            }
            if causes[player.index()].is_some()
                && has_rule(s, t, player, PlayerRules::CANT_LOSE_GAME)
            {
                causes[player.index()] = None;
                s.clear_empty_draw(player);
            }
        }
        if causes.iter().all(Option::is_none) {
            return Ok(acted);
        }
    }
    let losers = s.players().filter(|p| causes[p.index()].is_some());
    let mut lost = with_teammates(s, t, losers);
    if replaces {
        layers::refresh(s, t, sink)?;
        let saved;
        Losses { lost, saved } = replace(&mut Game::new(s, t, sink), losers, true)?;
        if lost.is_empty() {
            if s.outcome().is_none() && instead_of_losing::repeats(s, t, sink, saved)? {
                super::reveal_face_down(s, sink);
                s.end_game(crate::decision::Outcome::Draw);
            }
            return Ok(true);
        }
    }
    end(s, t, sink, &causes_of(s, &causes, lost))?;
    Ok(true)
}

/// Why each of `lost` loses: for their own cause in `own`, or for that of the teammate whose loss is
/// theirs too.
fn causes_of<L: Layout>(s: &State<L>, own: &Causes<L>, lost: PlayerSet) -> Causes<L> {
    let mut causes: Causes<L> = Table::filled(None);
    for player in lost.in_seat_order() {
        causes[player.index()] = own[player.index()].or_else(|| {
            (s.team(player).in_seat_order())
                .filter(|&mate| s.lose_together(mate).contains(player))
                .find_map(|mate| own[mate.index()])
        });
    }
    causes
}

/// Whether any of `rules`, each about losing or winning the game, is in force for `player` or for a
/// teammate who shares their totals (see [CR 810.8a]: "Players win and lose the game only as a team,
/// not as individuals."). The layers must be up to date.
///
/// [CR 810.8a]: https://yawgatog.com/resources/magic-rules/#R8108a
pub(crate) fn has_rule<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: PlayerRules,
) -> bool {
    (s.sharing_totals(player)).any(|player| player_rule_any(s, t, player, rules))
}

/// `losers` and the teammates who lose in the same event ([`State::lose_together`]). A player who
/// can't lose the game stays in it when the leader of their team loses (see [CR 101.2]: "the 'can't'
/// effect takes precedence"). Where totals are shared, the caller has asked already whether an
/// effect covers the team ([`has_rule`]), and a concession asks nothing.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
fn with_teammates<L: Layout>(s: &State<L>, t: &GameTable, losers: PlayerSet) -> PlayerSet {
    let mut all = losers;
    // A union: the order the losers are met in is nothing.
    for loser in losers.in_seat_order() {
        all = all.union(s.lose_together(loser).filter(|player| {
            s.shares_totals() || !player_rule_any(s, t, player, PlayerRules::CANT_LOSE_GAME)
        }));
    }
    all
}

/// Who leaves the game as `player` concedes: they, and those who lose with them.
pub(super) fn conceding<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<PlayerSet, Full> {
    let alone = PlayerSet::only(player);
    if s.lose_together(player) == alone {
        return Ok(alone);
    }
    // A player may concede while the layer results are stale.
    layers::refresh(s, t, sink)?;
    Ok(with_teammates(s, t, alone))
}

/// Whether `player` has at least `most` poison counters (see CR 704.5c). Out of line, so a
/// game with player counters pays for the read only after the life and library tests.
#[cold]
#[inline(never)]
fn poisoned<L: Layout>(s: &State<L>, player: Seat, most: u8) -> bool {
    s.player_counters_of(player, CounterKind::Poison) >= L::Count::from(most)
}

/// Only the controller's current abilities can replace that player's loss. See [CR 614.1a]:
/// "Effects that use the word 'instead' are replacement effects."
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
pub(super) fn sources<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut options = L::Queue::<Opt<L>, OPTIONS>::default();
    let kind = ReplacementKind::LosingGame;
    if s.replacing().is_some_and(|r| r.replaces(kind)) {
        for (slot, _, ability, ()) in replacement::replacements(s, t, kind, |slot, _, r| {
            (s.controller(slot) == player
                && matches!(
                    (r.replaces, r.rewrite),
                    (
                        Replaced::LosingGame(_),
                        Rewrite::ExileSourceAndSetLife(_) | Rewrite::Instead
                    )
                ))
            .then_some(())
        }) {
            crate::coverage::hit(ability);
            if options.as_slice().last() != Some(&Opt::Object(slot)) {
                options.push(Opt::Object(slot))?;
            }
        }
    }
    Ok(options)
}

/// What the life total of the controller of the permanent in `slot` becomes as it is exiled
/// instead of their losing the game ([`Rewrite::ExileSourceAndSetLife`]): the fixed number its
/// ability says, or their starting life total.
fn life_after<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> i64 {
    let fixed = replacement::replacements(s, t, ReplacementKind::LosingGame, |p, _, r| {
        if let Rewrite::ExileSourceAndSetLife(&Amount::Fixed(n)) = r.rewrite
            && p == slot
        {
            Some(i64::from(n))
        } else {
            None
        }
    })
    .next();
    fixed.map_or_else(
        || i64::from(t.format().starting_life(s.controller(slot))),
        |(.., n)| n,
    )
}

/// The source may itself be dealt lethal damage at the same time (see CR 704.5g–h).
/// Its controller chooses whether to exile it or let it go to the graveyard (see CR 400.6).
fn also_dies<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Result<bool, Full> {
    if !super::replaced::lethal(s, t).contains(slot) {
        // A toughness of zero does not destroy the creature (see CR 704.5f).
        return Ok(super::doomed(s, t).0.contains(slot));
    }
    Ok(!replacement::saves_from_damage(s, t, slot)?)
}

/// See [CR 616.1]: "the affected player chooses one to apply". Single effects
/// apply automatically. A choice inside a check uses the same recorded answers
/// as one made during resolution.
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
pub(super) fn choose<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    options: L::Queue<Opt<L>, OPTIONS>,
) -> Result<Option<L::Slot>, Full> {
    let picked = match options.as_slice() {
        [] => return Ok(None),
        [only] => *only,
        _ => {
            let d = Decision::options(
                player,
                DecisionKind::ChooseObject,
                options,
                Prompt::new(Purpose::Replace),
            );
            let pick = replacement::answer(game.state, game.sink, &d)?;
            d.candidates
                .option(pick)
                .expect("a loss replacement choice")
        }
    };
    let Opt::Object(slot) = picked else {
        debug_assert!(matches!(picked, Opt::Done));
        return Ok(None);
    };
    Ok(Some(slot))
}

/// A loss during resolution (see CR 104.3e) uses the resolution's answer record.
/// A win and a concession do not pass through this function. Returns who loses after all, with the
/// teammates who lose with them.
pub(crate) fn explicit<L: Layout>(
    game: &mut Game<'_, L>,
    losers: PlayerSet,
) -> Result<PlayerSet, Full> {
    if !game
        .table
        .replaces_any()
        .replaces(ReplacementKind::LosingGame)
    {
        return Ok(with_teammates(game.state, game.table, losers));
    }
    Ok(replace(game, losers, false)?.lost)
}

/// What came of the losses of one event.
struct Losses {
    /// Who loses, with the teammates who lose with them.
    lost: PlayerSet,
    /// Who doesn't lose after all, because their loss was replaced.
    saved: PlayerSet,
}

/// Replaces what it can of the losses of `losers`, and of the teammates who would lose with them.
///
/// Each affected player has one loss, even for several simultaneous reasons. Replacing
/// it leaves no loss for a second source (see [CR 614.5]: "it gets only one opportunity
/// to affect an event"). The table admits only the controller's starting life total, which the
/// format supplies (see CR 103.4), or a fixed number, both read before the source leaves, or
/// instructions of the ability ([`instead_of_losing`]), whose source stays unless they move it. An
/// effect of a resolved spell or ability ([`vellum_card::NextTime::LoseGame`]) also gives
/// instructions, and is used up.
///
/// A team that shares its totals has one loss, whoever it is for, so the first member whose effect
/// replaces it saves the team, and only that member does as the effect says. A leader's teammates
/// lose only if the leader's own loss is not replaced, and then an effect may replace theirs.
///
/// A failed draw expires at the check that finds it (see CR 704.5b), before those instructions draw
/// any card. Poison and commander damage are still there when state-based actions are checked again.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
fn replace<L: Layout>(
    game: &mut Game<'_, L>,
    losers: PlayerSet,
    state_based: bool,
) -> Result<Losses, Full> {
    let mut saved = PlayerSet::NOBODY;
    let mut exile = Bitboard::EMPTY;
    let mut restored: Vec<(Seat, i64)> = Vec::new();
    let mut instructed = Vec::new();
    // Those whose permanent gives the instructions, which may move their other permanents.
    let mut by_permanent = PlayerSet::NOBODY;
    // Those asked so far. Their teammates follow once their own losses are settled.
    let mut asked = losers;
    let mut waiting: Vec<Seat> = game.state.players_in_turn_order(losers).collect();
    waiting.reverse();
    loop {
        let Some(player) = waiting.pop() else {
            let lost = with_teammates(game.state, game.table, asked.without_all(saved));
            let next = lost.without_all(asked);
            if next.is_empty() {
                break;
            }
            asked = asked.union(next);
            waiting.extend(game.state.players_in_turn_order(next));
            waiting.reverse();
            continue;
        };
        if saved.contains(player) {
            continue;
        }
        let Some(by) = instead_of_losing::which(game, player)? else {
            continue;
        };
        let side = game.state.sharing_totals(player);
        saved = saved.union(side);
        if state_based {
            for player in side.in_seat_order() {
                game.state.clear_empty_draw(player);
            }
        }
        let slot = match by {
            instead_of_losing::By::Permanent(slot) => slot,
            instead_of_losing::By::Effect(instead) => {
                instructed.push((player, instead));
                continue;
            }
        };
        if let Some(instead) = instead_of_losing::of(game.state, game.table, slot) {
            instructed.push((player, instead));
            by_permanent.insert(player);
            continue;
        }
        restored.push((player, life_after(game.state, game.table, slot)));
        if state_based && also_dies(game.state, game.table, slot)? {
            let mut destinations = L::Queue::<Opt<L>, OPTIONS>::default();
            destinations.push_bounded(Opt::Object(slot));
            destinations.push_bounded(Opt::Done);
            if choose(game, player, destinations)?.is_none() {
                continue;
            }
        }
        exile.insert(slot);
    }
    let losses = Losses {
        lost: asked.without_all(saved),
        saved,
    };
    if saved.is_empty() {
        return Ok(losses);
    }
    // Each slot can represent several identical tokens. Only one replaces this loss.
    let mut selected = game.state.permanents_in(exile);
    while let Some(permanent) = game.state.next_permanent(&mut selected) {
        let slot = permanent.slot();
        if game.state.multiplicity(slot) > 1 {
            exile.remove(slot);
            exile.insert(zones::tokens::stack::split_one(
                game.state, game.sink, slot,
            )?);
        }
    }
    let mut left_behind = Bitboard::EMPTY;
    if state_based {
        // An effect that waited for the loss moves no permanent, so nothing is asked about those that
        // die with it. See CR 704.3: "performs all applicable state-based actions simultaneously as
        // a single event." A creature dying now cannot trigger on the life gain.
        let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
        let (mut dying, tokens, _) = super::doomed(s, t);
        let mut extra = super::read_additional_actions(s, t, &mut dying)?;
        if t.can(Capability::Battles) {
            crate::combat::battles::state_actions(s, t, &mut dying)?;
        }
        for &(player, _) in instructed.iter().filter(|(p, _)| by_permanent.contains(*p)) {
            let doomed = (&mut dying, &mut extra.sacrifices);
            left_behind |= instead_of_losing::dying_too(s, t, sink, player, doomed)?;
        }
        super::perform(s, t, sink, dying, tokens, extra, false, &[], Some(exile))?;
    } else {
        zones::move_all(game, exile, Zone::Exile, Reason::Exile)?;
    }
    for (player, total) in restored {
        // The ability of their own permanent sets it, whatever would have had them lose.
        let outer = game.sink.resolving_for.replace(player);
        let done = life::set_total(game, player, total);
        game.sink.resolving_for = outer;
        done?;
    }
    for (player, instead) in instructed {
        if game.state.outcome().is_none() {
            instead_of_losing::carry_out(game, player, instead, left_behind)?;
        }
    }
    Ok(losses)
}
