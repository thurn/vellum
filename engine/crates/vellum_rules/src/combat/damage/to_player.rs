//! Damage dealt to a player: the life it has them lose, and the poison counters of toxic.
//!
//! Implements: none. The damage module declares CR 120.

use vellum_card::Types;
use vellum_kernel::Number as _;

use super::life_floor::LifeLoss;
use super::records::note_dealt_damage;
use super::{tokens_dealing, tokens_of};
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::game::Game;
use crate::game::life;
use crate::game::radiation::LifeLossCause;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement;
use crate::state::{CounterKind, ObjectRef, State};
use crate::table::{Capability, GameTable};

/// Deals `amount` damage to `player` ([CR 120.3a]): "Damage dealt to a player by a source without
/// infect causes that player to lose that much life." Returns the event and, in a game with a
/// trigger on it, the player and the life lost to noncombat damage, to be matched once the damage
/// has settled ([`life::lost`]). A replacement of losing life changes the life lost and not the
/// damage. A player whose life total can't change is still dealt the damage, and loses no life
/// (see [CR 119.8]): "If an effect says that a player can't lose life, that player can't make an
/// exchange such that the player's life total would become lower". A player whom damage doesn't
/// cause to lose life is dealt it too, with every other result of it.
///
/// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
/// [CR 120.3a]: https://yawgatog.com/resources/magic-rules/#R1203a
#[inline]
pub(super) fn deal_to_player<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    player: Seat,
    amount: L::Count,
    combat: bool,
    base: LifeLoss<L>,
) -> Result<(vellum_kernel::event::Event<L>, LifeLost<L>), Full> {
    // Refresh before reading player rules, in case an earlier instruction in the same resolution
    // dirtied layers, and read before noting damage, which may make the layer results stale.
    if !base.amount.is_zero()
        && !game
            .table
            .rules_of(crate::state::RuleKind::Player)
            .is_empty()
    {
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    }
    let loses_life =
        !base.amount.is_zero() && rule_change::damage_takes_life(game.state, game.table, player);
    if game.table.can_either(
        // [`Capability::DamageToPlayersBySource`] comes with it.
        Capability::DealtDamageThisTurn,
        Capability::CombatDamageDealt,
    ) {
        note_dealt_damage(game, source, player, amount, combat)?;
    }
    let life = if loses_life {
        base.at_most(replacement::life_lost(
            game,
            player,
            base.amount,
            base.most.is_some(),
            LifeLossCause::Ordinary,
        )?)?
    } else {
        L::Count::ZERO
    };
    let lost = loses_life
        && game
            .table
            .can_either(Capability::LifeLost, Capability::Speed)
        && life::lost_to_damage(game.state, game.table, player, life, combat)?;
    let e = (game.state).damage_player(source, player, amount, combat, life)?;
    Ok((e, lost.then_some((player, life))))
}

/// A player who lost life to noncombat damage and how much, for the triggers on losing life.
pub(super) type LifeLost<L> = Option<(Seat, <L as Layout>::Count)>;

/// Gives `player`, just dealt combat damage by `source`, poison counters for its toxic
/// ([CR 702.164c]): "Combat damage dealt to a player by a creature with toxic causes that
/// creature’s controller to give the player a number of poison counters equal to that
/// creature’s total toxic value, in addition to the damage’s other results." Its total is the
/// sum of its toxic abilities' N ([CR 702.164b]): "A creature’s total toxic value is the sum of
/// all N values of toxic abilities that creature has." How much damage it dealt does not
/// matter once it dealt some. A source that is no longer a creature on the battlefield has no
/// toxic to read.
///
/// [CR 702.164b]: https://yawgatog.com/resources/magic-rules/#R702164b
/// [CR 702.164c]: https://yawgatog.com/resources/magic-rules/#R702164c
#[cold]
#[inline(never)]
pub(super) fn toxic<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    player: Seat,
    amount: L::Count,
) -> Result<(), Full> {
    let each = toxic_total(game.state(), game.table(), source);
    if each == 0 {
        return Ok(());
    }
    let total = each.saturating_mul(tokens_dealing::<L>(tokens_of(game.state(), source), amount));
    // The creature's controller gives the player the counters.
    let by = game.state().controller(source.slot);
    let count = L::Count::try_from_u64(total).ok_or(Full::here())?;
    crate::zones::counters::give_player_counters(game, player, by, CounterKind::Poison, count)?;
    Ok(())
}

/// The total toxic value of `source`, 0 unless it is a creature on the battlefield: that
/// of one token for a stack of them ([`tokens_dealing`]).
pub(super) fn toxic_total<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> u64 {
    if !s.is_current(source)
        || !s.object(source.slot).on_battlefield()
        || !s.derived(source.slot).types.contains(Types::CREATURE)
    {
        return 0;
    }
    s.abilities(t, source.slot)
        .filter_map(|(_, ability)| {
            let n = ability.toxic_value()?;
            crate::coverage::hit(ability);
            Some(u64::from(n))
        })
        .sum()
}
