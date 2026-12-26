//! Rule changes that prevent players from being targeted.
//!
//! Implements: none. Filters targets under the rules declared by the parent module.

use vellum_card::{Colors, Governed, PlayerRules};

use crate::PlayerSet;
use crate::replacement::protection::{Threat, player_protection_giver};

use super::{GameTable, Layout, RuleKind, Rules, Seat, State};

/// Whether a rule prevents the spell or ability from targeting `player`. Hexproof
/// ([CR 702.11c]) means "You can’t be the target of spells or abilities your opponents
/// control." Its color variants only apply to matching spells or ability sources
/// (see CR 702.11d). Protection from each opponent
/// stops what an opponent controls (see CR 702.16k). Protection from everything blocks every source (see CR 702.16j).
/// Protection from a quality stops the sources that have it, which `threat` describes (see
/// CR 702.16b).
/// The same table mask gates these rules for games that use none of them.
///
/// [CR 702.11c]: https://yawgatog.com/resources/magic-rules/#R70211c
#[inline]
pub(crate) fn player_targeting_blocked<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    you: Seat,
    threat: Threat<L>,
    colors: impl FnOnce() -> Colors,
) -> bool {
    let of_kind = t.rules_of(RuleKind::Player);
    !of_kind.is_empty() && blocks(s, t, player, you, of_kind, threat, colors)
}

/// Reads the table mask once for the whole set of candidates.
#[inline]
pub(crate) fn filter_player_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    players: PlayerSet,
    you: Seat,
    threat: Threat<L>,
    colors: impl Fn() -> Colors,
) -> PlayerSet {
    let of_kind = t.rules_of(RuleKind::Player);
    if of_kind.is_empty() {
        players
    } else {
        filter_blocked(s, t, players, you, of_kind, threat, colors)
    }
}

#[cold]
#[inline(never)]
fn filter_blocked<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    players: PlayerSet,
    you: Seat,
    of_kind: Rules,
    threat: Threat<L>,
    colors: impl Fn() -> Colors,
) -> PlayerSet {
    players.filter(|player| !blocks(s, t, player, you, of_kind, threat, &colors))
}

#[cold]
#[inline(never)]
fn blocks<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    you: Seat,
    of_kind: Rules,
    threat: Threat<L>,
    colors: impl FnOnce() -> Colors,
) -> bool {
    let rules = s.rules_for(player).common(of_kind);
    let mut quality = false;
    let changes = rules.iter().fold(PlayerRules::default(), |all, id| {
        if let Governed::Player(changes) = t.rule(id).what {
            return all.union(changes);
        }
        assert!(
            matches!(t.rule(id).what, Governed::PlayerProtection(_)),
            "a player rule"
        );
        quality = true;
        all
    });
    // See [CR 702.18a](https://yawgatog.com/resources/magic-rules/#R70218a):
    // "This permanent or player can't be the target of spells or abilities."
    changes.intersects(PlayerRules::PROTECTION_FROM_EVERYTHING.union(PlayerRules::SHROUD))
        || (s.opponents_of(player).contains(you)
            && (changes.intersects(PlayerRules::PROTECTION_FROM_OPPONENTS)
                || ((changes.intersects(PlayerRules::HEXPROOF)
                    || (!changes.hexproof_colors().is_empty()
                        && changes.hexproof_colors().intersects(colors())))
                    && !super::ignores_opponent_hexproof(s, t, you))))
        || (quality && player_protection_giver(s, t, player, threat).is_some())
}
