//! What happens to unspent mana as a step or phase ends (see [CR 500.5]): "Then any unspent mana
//! left in a player's mana pool empties." Kept mana stays until end of combat or of the turn,
//! and a rule change on a player ([`vellum_card::PlayerRules::unspent_mana`]) may keep their
//! mana or replace losing it.
//!
//! Implements: none. The turn module declares CR 500.5.
//!
//! [CR 500.5]: https://yawgatog.com/resources/magic-rules/#R5005

use crate::continuous::{layers, rule_change};
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{State, TurnStep};
use crate::table::{Capability, GameTable};
use vellum_card::PlayerRules;
use vellum_kernel::Number as _;
use vellum_kernel::mana_memory::{Keeps, TakenMana};

/// Whether a player keeps the mana they don't lose until end of combat as `step` ends: a step
/// of the combat phase but its last, the end of combat step.
///
/// See [CR 106.4]: "Each player's mana pool empties at the end of each step and phase, and the
/// player is said to lose this mana." See [CR 702.189a]: "Until end of combat, you don't lose
/// this mana as steps and phases end."
///
/// [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064
/// [CR 702.189a]: https://yawgatog.com/resources/magic-rules/#R702189a
#[inline]
pub(super) fn keeps_combat_mana(step: TurnStep) -> bool {
    matches!(
        step,
        TurnStep::BeginningOfCombat
            | TurnStep::DeclareAttackers
            | TurnStep::DeclareBlockers
            | TurnStep::FirstStrikeDamage
            | TurnStep::CombatDamage
    )
}

/// The kept mana that stays as `step` ends: that of combat during combat
/// ([`keeps_combat_mana`]), and that of the turn until the cleanup step ends, when "until end
/// of turn" is over (see CR 514.2).
#[inline]
pub(super) fn keeps(step: TurnStep) -> Keeps {
    Keeps {
        combat: keeps_combat_mana(step),
        turn: step != TurnStep::Cleanup,
    }
}

/// Empties each player's mana pool as a step or phase ends, but for the kept mana that
/// `keeps` says stays.
#[inline]
pub(super) fn empty_pools<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    keeps: Keeps,
) -> Result<(), Full> {
    if t.can(Capability::KeepsUnspentMana) {
        return empty_under_rules(s, t, sink, keeps);
    }
    s.empty_mana_pools(keeps);
    Ok(())
}

/// [`empty_pools`] in a game with a card that keeps unspent mana, makes it another color or has a
/// player lose life for it. The
/// rule changes in force are read before any mana is lost, as a replacement effect must exist
/// before the event it replaces (see [CR 614.4]): "Replacement effects must exist before the
/// appropriate event occurs".
///
/// [CR 614.4]: https://yawgatog.com/resources/magic-rules/#R6144
#[cold]
#[inline(never)]
fn empty_under_rules<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    keeps: Keeps,
) -> Result<(), Full> {
    layers::refresh(s, t, sink)?;
    let mut rules = [vellum_card::UnspentMana::default(); Seat::ALL.len()];
    let mut held = [0; Seat::ALL.len()];
    for player in s.players().in_seat_order() {
        rules[player.index()] = rule_change::unspent_mana(s, t, player);
        held[player.index()] = held_for_life(s, t, player);
    }
    s.empty_mana_pools_under(keeps, |player| rules[player.index()])?;
    for player in s.players_in_turn_order(s.players()) {
        // Mana that is kept or becomes another color instead isn't lost.
        let held = held[player.index()];
        if held > 0 {
            let lost = held - s.player(player).unspent_mana();
            lose_life_for(&mut Game::new(s, t, sink), player, lost)?;
        }
    }
    Ok(())
}

/// How much unspent mana `player` has, if a rule change in force has them lose life for losing it
/// ([`PlayerRules::UNSPENT_MANA_LOSES_LIFE`]), or else 0.
fn held_for_life<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> i64 {
    if t.can(Capability::KeepsUnspentMana)
        && rule_change::player_rule_any(s, t, player, PlayerRules::UNSPENT_MANA_LOSES_LIFE)
    {
        s.player(player).unspent_mana()
    } else {
        0
    }
}

/// `player` loses all their unspent mana to an effect that says so, and life for it where a rule
/// change says that they do. Returns the mana that was lost.
#[cold]
#[inline(never)]
pub(crate) fn lose_all<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
) -> Result<TakenMana<L>, Full> {
    if game.table.can(Capability::KeepsUnspentMana) {
        layers::refresh(game.state, game.table, game.sink)?;
        // "If you would lose unspent mana, that mana becomes colorless instead": none is lost, of any
        // color.
        let rules = rule_change::unspent_mana(game.state, game.table, player).replaced();
        if !rules.is_empty() {
            game.state.lose_unspent_mana_under(player, rules)?;
            return Ok(TakenMana::default());
        }
    }
    let lost = held_for_life(game.state, game.table, player);
    let taken = game.state.take_unspent_mana(player);
    lose_life_for(game, player, lost)?;
    Ok(taken)
}

/// "A player losing unspent mana causes that player to lose that much life." Nothing deals damage, and
/// the player loses the life before anything else happens. The loss is the static ability's, not that
/// of a spell or ability that is resolving meanwhile.
fn lose_life_for<L: Layout>(game: &mut Game<'_, L>, player: Seat, lost: i64) -> Result<(), Full> {
    if lost <= 0 {
        return Ok(());
    }
    let life = L::Life::try_from_i64(lost).ok_or(Full::here())?;
    let resolving_for = game.sink.resolving_for.take();
    let done = life::lose(game, player, life);
    game.sink.resolving_for = resolving_for;
    done
}
