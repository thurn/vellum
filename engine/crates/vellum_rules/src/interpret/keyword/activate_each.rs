//! "Target player activates a mana ability of each land they control"
//! ([`vellum_card::PlayersEffect::ActivateManaAbilityOfEach`]).
//!
//! The player activates the abilities while the spell or ability resolves (see [CR 605.3a]): "A player
//! may activate an activated mana ability whenever they have priority, whenever they are casting a
//! spell or activating an ability that requires a mana payment, or whenever a rule or effect asks for a
//! mana payment". An instruction may have them do it, too. Each "resolves immediately after it is
//! activated" (see [CR 605.3b]).
//!
//! Implements: none. `mana::pay` implements the activation of a mana ability.
//!
//! [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
//! [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b

use vellum_card::{Filter, Players, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, CostAction, Stop};
use crate::continuous::layers;
use crate::decision::{DecisionKind, Opt};
use crate::filter::Evaluate as _;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::mana;
use crate::resolution::Resolution;
use crate::state::{ObjectRef, Pending, State};
use crate::table::GameTable;
use crate::zones::tokens::answered;
use crate::zones::tokens::stack::apart;

/// Each of `players` activates a mana ability of each permanent they control that `among` accepts, one
/// at a time. Those whose order changes nothing come first ([`in_any_order`]), since their mana can pay
/// for an ability that costs mana. Then the player says which
/// permanent is next, until none that is left has an ability to activate. For a permanent with several
/// abilities or kinds of mana, the player says which. The outcome of the instruction before is kept.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: &Filter,
) -> Result<Outcome<L>, Stop> {
    for player in run.in_turn_order(players) {
        let you = run.resolution().controller();
        let words = run.scene().words();
        let (game, resolution) = run.resolving();
        layers::refresh(game.state, game.table, game.sink)?;
        let mut left = Vec::new();
        for slot in game.state.battlefield().to_vec() {
            let (s, t) = (&*game.state, game.table);
            if s.controller(slot) != player || !among.matches(s, t, slot, you, &words) {
                continue;
            }
            // Each token of a stack is a permanent of its own to activate.
            let tokens = apart(game.state, game.sink, Bitboard::single(slot), u64::MAX)?;
            for one in tokens.one_per_stack().sorted(|slot| slot) {
                left.push(game.state.object_ref(one));
            }
        }
        while let Some(option) = next(game, resolution, player, &left)? {
            let slot = activate(game, player, option)?;
            left.retain(|object| object.slot != slot);
            settle(game, resolution)?;
        }
        layers::refresh(game.state, game.table, game.sink)?;
    }
    Ok(run.outcome())
}

/// The next ability that `player` activates of the permanents `left` that they still control, or `None`
/// once none of those has one that can be activated. A question names one permanent or the abilities
/// of one, never the abilities of several, so that the player sees what each answer does.
fn next<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    left: &[ObjectRef<L>],
) -> Result<Option<Opt<L>>, Stop> {
    layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (&*game.state, game.table);
    let among: Bitboard<L::Slot> = (left.iter())
        .filter(|&&object| s.permanent(object).is_some() && s.controller(object.slot) == player)
        .map(|object| object.slot)
        .collect();
    if among.is_empty() {
        return Ok(None);
    }
    let options = mana::options_among(s, t, player, among)?;
    let options = options.as_slice();
    let sources: Bitboard<L::Slot> = options.iter().map(|&option| source(option)).collect();
    if sources.is_empty() {
        return Ok(None);
    }
    let any_order = in_any_order(s, t, options, sources);
    // In battlefield order, as `left` is, never slot order: the taps' events are seen in this order.
    let free = (left.iter().map(|object| object.slot)).find(|&slot| any_order.contains(slot));
    let slot = if let Some(slot) = free.or(sources.one_per_stack().sole()) {
        slot
    } else {
        let prompt = Prompt::new(Purpose::Choose);
        choices::pick(game, resolution, player, sources, prompt)?
    };
    let own = || (options.iter().copied()).filter(move |&option| source(option) == slot);
    let first = own().next().expect("an ability of a source");
    if own().count() == 1 {
        return Ok(Some(first));
    }
    // What a player sees apart is the mana, or the cost where one ability has a cost of mana.
    let (kind, purpose) = if own().all(|option| matches!(option, Opt::Mana { .. })) {
        (DecisionKind::ChooseObject, Purpose::ManaColor)
    } else {
        (DecisionKind::Mode, Purpose::CostChoice)
    };
    let (prompt, about) = (Prompt::new(purpose), Bitboard::single(slot));
    choices::option(game, resolution, player, kind, own(), prompt, about).map(Some)
}

/// The permanents among `sources`, those of `options`, that may be activated before or after the others
/// with the same result. One whose ability costs mana, another permanent or itself is none of them. Nor,
/// beside such a one, is one whose ability has a condition: "Activate only if you control five or more
/// lands" may stop being true as a land is sacrificed for mana.
fn in_any_order<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    options: &[Opt<L>],
    sources: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "only an ability offered by its index can cost anything else"
    )]
    let costs_another = |option: &Opt<L>| match *option {
        Opt::Activate { slot, ability } => !mana::costs_no_other(s, t, slot, ability),
        _ => false,
    };
    let with = |accepts: &dyn Fn(&Ability) -> bool| -> Bitboard<L::Slot> {
        (options.iter().map(|&option| source(option)))
            .filter(|&slot| {
                (s.abilities(t, slot)).any(|(_, a)| a.kind() == AbilityKind::Mana && accepts(a))
            })
            .collect()
    };
    let priced: Bitboard<L::Slot> = (options.iter().filter(|option| costs_another(option)))
        .map(|&option| source(option))
        .collect();
    let ordered = priced
        | with(&|a| {
            [
                CostAction::Sacrifice,
                CostAction::Exile,
                CostAction::ReturnToHand,
            ]
            .into_iter()
            .any(|action| a.cost().does(action))
        });
    if ordered.is_empty() {
        sources
    } else {
        sources & !(ordered | with(&|a| a.condition().is_some()))
    }
}

/// The permanent whose mana ability `option` activates.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "every option of a mana ability is one of these two"
)]
fn source<L: Layout>(option: Opt<L>) -> L::Slot {
    match option {
        Opt::Mana { slot, .. } | Opt::Activate { slot, .. } => slot,
        _ => unreachable!("an activation of a mana ability"),
    }
}

/// `player` activates the mana ability that `option` names, and the permanent it is of is returned.
/// What it asks is left open ([`settle`]).
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "every option of a mana ability is one of these two"
)]
fn activate<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    option: Opt<L>,
) -> Result<L::Slot, Stop> {
    let slot = source(option);
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    let permanent = s.permanent_at(slot).expect("a permanent offered");
    sink.enter_action(player);
    let done = match option {
        Opt::Mana { color, .. } => mana::activate(s, t, sink, permanent, color),
        Opt::Activate { ability, .. } => mana::begin_instant(s, t, sink, permanent, ability),
        _ => unreachable!("an activation of a mana ability"),
    };
    sink.leave();
    done?;
    Ok(slot)
}

/// Asks what the activation under way asks, until it is done.
fn settle<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
) -> Result<(), Stop> {
    loop {
        let pending: Pending<L> = game.state.pending().clone();
        let asked = mana::question::decision(game.state, game.table, game.sink, &pending);
        let Some(decision) = asked else {
            return Ok(());
        };
        let decision = decision?;
        let choice = resolution.answer(game, &decision)?;
        let parted = answered::in_decision(game.state, game.sink, &decision, choice)?;
        let (decision, choice) = parted.unwrap_or((decision, choice));
        let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
        sink.enter_action(decision.player);
        let done = mana::question::answer(s, t, sink, &pending, &decision, choice);
        sink.leave();
        done.expect("a question of a mana ability")?;
    }
}
