//! Continuous effects that wait for a player's turn: control of a player during their next
//! turn or combat phase, and an extra turn.

use vellum_card::{ControlSpan, Players};

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Continuous, Duration};

use super::start;

/// [`TurnEffect::ControlPlayer`](vellum_card::TurnEffect::ControlPlayer): "You control [player]
/// during [span]" (see [CR 724.1]): an effect on each player named, which waits for that player's
/// next turn ([`State::begin_turn`](crate::state::State::begin_turn)) or combat phase
/// ([`State::begin_step`](crate::state::State::begin_step)). The outcome is how many players it
/// is on. A span with an extra turn after the controlled one
/// ([`ControlSpan::NextTurnThenExtra`]) adds that turn as the controlled turn begins, so it never
/// follows the turn under way.
///
/// [CR 724.1]: https://yawgatog.com/resources/magic-rules/#R7241
pub(crate) fn control_player_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    span: ControlSpan,
) -> Result<Outcome<L>, Full> {
    let controller = run.resolution().entry.controller();
    let named = run.scene().players(players);
    control_by(run, controller, named, span)
}

/// [`TurnEffect::ControlPlayerBy`](vellum_card::TurnEffect::ControlPlayerBy): the same, by the player
/// `controller` names. A target that is illegal names nobody, so nothing is controlled (see
/// CR 608.2b).
#[cold]
#[inline(never)]
pub(crate) fn control_player_by_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    controller: Players,
    player: Players,
    span: ControlSpan,
) -> Result<Outcome<L>, Full> {
    let named = run.scene().players(player);
    // A player who has left the game controls nobody (see CR 800.4b).
    let controller = run.scene().players(controller).sole();
    let Some(controller) = controller.filter(|&seat| run.state().players().contains(seat)) else {
        return Outcome::of(Bitboard::EMPTY, 0);
    };
    control_by(run, controller, named, span)
}

/// An effect on each player `named`, which `controller` controls.
fn control_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    controller: crate::ids::Seat,
    named: crate::PlayerSet,
    span: ControlSpan,
) -> Result<Outcome<L>, Full> {
    if matches!(
        span,
        ControlSpan::ThisResolution | ControlSpan::ThatSpellResolving
    ) {
        return control_during_resolution(run, (controller, named), span);
    }
    let (game, resolution) = run.resolving();
    let mut count = 0;
    // A team that takes its turns together is controlled as one (see CR 805.8).
    let named = game.state.turn_takers(named);
    for controlled in game.state.players_in_turn_order(named) {
        let control = Continuous::Control {
            controlled,
            controller,
            span,
        };
        // It lasts until the turn or phase it waits for begins, which ends it (see CR 724.1b: "If a turn
        // is skipped, any pending player-controlling effects wait until the player who would
        // be affected actually takes a turn.").
        start(game, resolution, control, Duration::Indefinite)?;
        count += 1;
    }
    Outcome::of(Bitboard::EMPTY, count)
}

/// [`ControlSpan::ThisResolution`] and [`ControlSpan::ThatSpellResolving`] of the players `named`
/// by `controller`: a limited duration (see [CR 724.2]). The first starts now and ends with the
/// resolution (`stack::resolve`). The second is an effect on each spell that the instruction before
/// cast, which the kernel applies as that spell begins to resolve. The outcome is the one before,
/// so that "that card" still names the card chosen.
///
/// [CR 724.2]: https://yawgatog.com/resources/magic-rules/#R7242
#[cold]
#[inline(never)]
fn control_during_resolution<L: Layout>(
    run: &mut Run<'_, '_, L>,
    (controller, named): (crate::ids::Seat, crate::PlayerSet),
    span: ControlSpan,
) -> Result<Outcome<L>, Full> {
    let outcome = run.outcome();
    let cast = run.scene().objects(vellum_card::Objects::Those);
    let (game, resolution) = run.resolving();
    for controlled in game.state.players_in_turn_order(named) {
        if span == ControlSpan::ThisResolution {
            game.state.begin_scoped_control(controlled, controller);
            continue;
        }
        let spells: Vec<_> = (game.state.stack().iter())
            .filter_map(vellum_kernel::state::StackEntry::spell)
            .filter(|spell| cast.contains(spell.slot))
            .filter_map(|spell| game.state.spell(spell))
            .collect();
        for spell in spells {
            let control = Continuous::ControlAsItResolves {
                spell,
                controlled,
                controller,
            };
            start(game, resolution, control, Duration::Indefinite)?;
        }
    }
    Ok(outcome)
}

/// [`TurnEffect::ExtraTurn`](vellum_card::TurnEffect::ExtraTurn): "[Player] takes an extra turn after
/// this one" (see [CR 500.7]): an effect on each player named, which the next turn's beginning
/// takes ([`State::begin_turn`](crate::state::State::begin_turn)). They are added "one at a
/// time, in APNAP order", and "The most recently created turn will be taken first", so the
/// player last in turn order takes theirs first. The outcome is how many players it is on.
///
/// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
pub(crate) fn extra_turn_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    ability: Option<crate::card::AbilityIx>,
) -> Result<Outcome<L>, Full> {
    add_extra_turns(run, players, ability, None)
}

/// The extra turn a player wins by an instruction that itself settles who takes it: "takes an
/// extra turn after this one". See [CR 500.7]: "Some effects can give a player extra turns."
///
/// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
pub(crate) fn extra_turn_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
) -> Result<(), Full> {
    let (game, resolution) = run.resolving();
    let turn = Continuous::ExtraTurn(game.state.turn_taker(player), None, None);
    // It lasts until its turn begins or is skipped.
    start(game, resolution, turn, Duration::Indefinite)
}

/// [`KeywordEffect::ExtraTurn`](vellum_card::KeywordEffect::ExtraTurn): an extra turn with a rule
/// changed during it. The turn keeps the number of the rule change, which begins as that turn
/// does ([`State::begin_turn`](crate::state::State::begin_turn)).
pub(crate) fn extra_turn_with_rule<L: Layout>(
    run: &mut Run<'_, '_, L>,
    extra: vellum_card::effect::ExtraTurn,
) -> Result<Outcome<L>, Full> {
    let rule = run.game().table.rule_id(extra.rule);
    debug_assert!(rule.is_some(), "the game numbers a rule change it names");
    add_extra_turns(run, extra.player, extra.delayed, rule)
}

fn add_extra_turns<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    ability: Option<crate::card::AbilityIx>,
    rule: Option<vellum_kernel::rule_changes::RuleId>,
) -> Result<Outcome<L>, Full> {
    let named = run.scene().players(players);
    let (game, resolution) = run.resolving();
    let trigger =
        ability.map(|ability| crate::stack::delayed_triggers::source(resolution, ability));
    let mut count = 0;
    // One turn for a team that takes its turns together, whichever teammates are named.
    let named = game.state.turn_takers(named);
    for player in game.state.players_in_turn_order(named) {
        // It lasts until its turn begins or is skipped.
        start(
            game,
            resolution,
            Continuous::ExtraTurn(player, trigger, rule),
            Duration::Indefinite,
        )?;
        count += 1;
    }
    Outcome::of(Bitboard::EMPTY, count)
}
