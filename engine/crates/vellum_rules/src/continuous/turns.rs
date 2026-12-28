//! Continuous effects that wait for a player's turn: control of a player during their next
//! turn or combat phase, and an extra turn.

use vellum_card::{ControlSpan, Players};

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Continuous, Duration};

use super::start;

/// [`Effect::ControlPlayer`](vellum_card::Effect::ControlPlayer): "You control [player]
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
    let (game, resolution) = run.resolving();
    let mut count = 0;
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

/// [`Effect::ExtraTurn`](vellum_card::Effect::ExtraTurn): "[Player] takes an extra turn after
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
    let turn = Continuous::ExtraTurn(player, None, None);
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
