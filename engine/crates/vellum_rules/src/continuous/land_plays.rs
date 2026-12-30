//! How many lands a player may play this turn: the format's number and the extra land plays
//! the rule changes in force for them add (see [CR 305.2]): "A player can normally play one
//! land during their turn; however, continuous effects may increase this number." None while a
//! rule change says that they can't play lands. A game whose cards make no such change asks one
//! test of its table. The extra loyalty activations of a turn add up the same way.
//!
//! [CR 305.2]: https://yawgatog.com/resources/magic-rules/#R3052
//!
//! Implements: none. Counts the land plays the turn module compares (see CR 305.2a).

use vellum_card::{Ability, Governed, RuleChange};
use vellum_kernel::effects::{Affects, Payload};

use super::rule_change::{maker_of, object_rules, own_condition_holds, unignored};
use crate::filter;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::{Capability, GameTable};

/// The number of lands `player` can play this turn (see [CR 305.2a]): "compare the number of
/// lands the player can play this turn with the number of lands they have already played this
/// turn". The format's number, one in every format so far, and the extra plays of each
/// permanent whose static ability makes a [`Governed::ExtraLandPlays`] for `player` and of each
/// resolved spell or ability that made one. None for a player who can't play lands
/// ([`cant_play_lands`]), before any extra play is counted. After one test, the format's number in
/// a game whose cards make no such change.
///
/// [CR 305.2a]: https://yawgatog.com/resources/magic-rules/#R3052a
#[inline]
pub(crate) fn land_plays<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u32 {
    let normal = u32::from(t.format().lands_each_turn());
    if !t.changes_land_plays() {
        return normal;
    }
    if cant_play_lands(s, t, player) {
        return 0;
    }
    let of_kind = t.rules_of(RuleKind::ExtraLandPlays);
    if of_kind.is_empty() {
        return normal;
    }
    normal + total_extra(s, t, player, of_kind)
}

/// Whether a rule change in force stops `player` from playing any land ([`Governed::PlayLands`]),
/// whatever lets them play one (see [CR 101.2]): "When a rule or effect allows or directs something to
/// happen, and another effect states that it can't happen, the "can't" effect takes precedence." Not
/// one whose maker the player ignores ([`unignored`]).
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn cant_play_lands<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let of_kind = t.rules_of(RuleKind::CantPlayLands);
    !of_kind.is_empty() && !unignored(s, t, player, s.rules_for(player).common(of_kind)).is_empty()
}

/// How many more lands `player` may play this turn ([`land_plays`]), none once they have played
/// as many as they can.
pub fn land_plays_left<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u32 {
    land_plays(s, t, player).saturating_sub(u32::from(s.player(player).lands_played()))
}

/// How many more loyalty abilities of each planeswalker they control `player` may activate this
/// turn than the one that the rules allow (see CR 606.3,
/// [`Governed::ExtraLoyaltyActivations`]). One test in a game
/// whose cards make no such change.
#[inline]
pub(crate) fn extra_loyalty_activations<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> u32 {
    let of_kind = t.rules_of(RuleKind::ExtraLoyaltyActivations);
    if of_kind.is_empty() {
        return 0;
    }
    total_extra(s, t, player, of_kind)
}

/// How many more times than once `player` may activate each power-up ability of the permanents
/// they control ([`Governed::ExtraPowerUpActivations`]), in a game whose cards make such a change.
pub(crate) fn extra_power_up_activations<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> u32 {
    total_extra(s, t, player, t.rules_of(RuleKind::ExtraPowerUpActivations))
}

/// Whether some permanent or effect says that `player` can't activate power-up abilities.
pub(crate) fn power_ups_banned<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    total_extra(s, t, player, t.rules_of(RuleKind::CantActivatePowerUp)) > 0
}

/// The number that `rule`, a change that adds land plays or activations, adds: 1 for a ban, of
/// which only whether there is one is asked.
fn added(rule: &RuleChange) -> u32 {
    if let Governed::ExtraLandPlays(n)
    | Governed::ExtraLoyaltyActivations(n)
    | Governed::ExtraPowerUpActivations(n) = rule.what
    {
        u32::from(n)
    } else if let Governed::ActivateAbilities { .. } = rule.what {
        1
    } else {
        unreachable!("a rule change of a kind that adds land plays or activations")
    }
}

/// The extra land plays of [`land_plays`] or the extra activations of
/// [`extra_loyalty_activations`] in a game whose cards make some, of `of_kind`: the
/// sum over the permanents that make one in force for `player`, each counted once for each such
/// rule it makes, and over the effects of resolved spells and abilities on `player`. A rule change is numbered once for the game, so two permanents with the same
/// ability are counted as two, as two Explorations let a player play three lands. The sum is
/// not bounded by a byte: there are at most as many rules as [`Rules::CAPACITY`], each adding
/// at most 255, on each permanent.
#[cold]
#[inline(never)]
fn total_extra<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, of_kind: Rules) -> u32 {
    let in_force = s.rules_for(player).common(of_kind);
    if in_force.is_empty() {
        return 0;
    }
    let lost = s.any_abilities_lost();
    let mut total = 0;
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(in_force).iter() {
            let rule = t.rule(id);
            if filter::is_for(&rule.players, player, d.controller)
                && (!lost || maker_of(s, t, maker, id).is_some())
                && own_condition_holds(s, t, maker, id)
            {
                total += added(rule) * times_made(s, t, maker, rule);
            }
        }
    }
    // "You may play an additional land this turn." Each resolution made an entry of its own, so
    // two of them add two plays, as two permanents do.
    for effect in s.effects() {
        if let (Affects::Player(who), Payload::Rule(id)) = (effect.affected, effect.payload)
            && who == player
            && in_force.contains(id)
        {
            total += added(t.rule(id));
        }
    }
    total
}

/// How many abilities of the permanent in `maker`, which makes `rule`, say it. An effect that gave
/// it the ability twice gave it two, and each adds a land play or a loyalty activation. The rule may
/// also be one that the permanent prints, as when it became a copy of another card.
fn times_made<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: L::Slot,
    rule: &'static RuleChange,
) -> u32 {
    if !t.can(Capability::GrantsRule) {
        return 1;
    }
    let says = |(_, a): &(_, &Ability)| a.rule().is_some_and(|said| std::ptr::eq(said, rule));
    let abilities = s.abilities(t, maker).filter(says).count();
    u32::try_from(abilities).unwrap_or(u32::MAX).max(1)
}
