//! Rule changes on the players themselves ([`PlayerRules`]): "Your life total can't change",
//! "Players can't gain life", "You have no maximum hand size", "You gain protection from
//! everything", "Each opponent can't draw more than one card each turn".
//!
//! Implements: none. Reads rule changes after continuous effects have applied.

use vellum_card::{Governed, HandSize, ManaColor, PlayerRules, Protection, UnspentMana};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::effects::{Affects, Payload};

use super::{maker_of, merged_rules, object_rules, own_condition_holds};

use crate::continuous::settled_protection;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::protection::{Threat, player_protection_giver};
use crate::state::{Count, RuleKind, Rules, State};
use crate::table::{Capability, GameTable};

/// Whether damage dealt to `player` has them lose life: their life total can go down
/// ([`life_can_fall`]) and no rule change says that damage doesn't cause them to lose life. It
/// replaces only that result of the damage (see CR 120.3a), so payments and other losses of life
/// don't ask here. One test of all three changes.
#[inline]
pub(crate) fn damage_takes_life<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    !player_rule_any(
        s,
        t,
        player,
        PlayerRules::LIFE_CANT_CHANGE
            .union(PlayerRules::CANT_LOSE_LIFE)
            .union(PlayerRules::NO_LIFE_LOSS_FROM_DAMAGE),
    )
}

/// Whether `player`'s life total can go down: no rule change in force says it can't change, as
/// "Until your next turn, your life total can't change" does (see [CR 119.7], see [CR 119.8]), or
/// that they can't lose life. One test of both changes, and one AND while no card in the game makes
/// a change to players. Every loss of life and every payment of life asks here, and every gain asks
/// [`life_can_rise`].
///
/// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
/// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
#[inline]
pub(crate) fn life_can_fall<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    !player_rule_any(
        s,
        t,
        player,
        PlayerRules::LIFE_CANT_CHANGE.union(PlayerRules::CANT_LOSE_LIFE),
    )
}

/// Whether `player`'s life total can go up: no rule change in force says their life total
/// can't change or that they can't gain life (see [CR 119.7]): "If an effect says that a player
/// can't gain life, that player can't make an exchange such that the player's life total would
/// become higher ... a replacement effect that would replace a life gain event affecting that
/// player won't do anything." One test of both changes, and one AND while no card in the game
/// makes a change to players. Every gain of life asks here before any replacement applies.
///
/// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
#[inline]
pub(crate) fn life_can_rise<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    !player_rule_any(
        s,
        t,
        player,
        PlayerRules::LIFE_CANT_CHANGE.union(PlayerRules::CANT_GAIN_LIFE),
    )
}

/// Whether `player` has protection from everything (see [CR 702.16j]): "Such a permanent or player
/// can't be targeted by spells or abilities and can't be enchanted by Auras. ... All damage
/// that would be dealt to such a permanent or player is prevented." One AND while no card in
/// the game makes a change to players.
///
/// [CR 702.16j]: https://yawgatog.com/resources/magic-rules/#R70216j
#[inline]
pub fn protected_from_everything<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    player_rule(s, t, player, PlayerRules::PROTECTION_FROM_EVERYTHING)
}

/// Whether `player` has protection from `threat`, which `by` controls: from everything, from
/// each of their opponents if `by` is one (see [CR 702.16k]): "A permanent or player with
/// protection from a specific player has protection from each object that player controls", or
/// from a quality of it ([`player_protection_giver`]). One AND while no card in the game makes a
/// change to players.
///
/// [CR 702.16k]: https://yawgatog.com/resources/magic-rules/#R70216k
#[inline]
pub(crate) fn protected_from<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    threat: Threat<L>,
    by: impl FnOnce() -> Option<Seat>,
) -> bool {
    let of_kind = t.rules_of(RuleKind::Player);
    if of_kind.is_empty() {
        return false;
    }
    let rules = s.rules_for(player).common(of_kind);
    let protections =
        PlayerRules::PROTECTION_FROM_EVERYTHING.union(PlayerRules::PROTECTION_FROM_OPPONENTS);
    !rules.is_empty()
        && gives_protection(t, rules, protections)
        && protected(s, t, player, rules, threat, by)
}

/// [`protected_from`] while `rules`, changes to `player`, are in force.
#[cold]
#[inline(never)]
fn protected<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: Rules,
    threat: Threat<L>,
    by: impl FnOnce() -> Option<Seat>,
) -> bool {
    makes(t, rules, PlayerRules::PROTECTION_FROM_EVERYTHING)
        || (makes(t, rules, PlayerRules::PROTECTION_FROM_OPPONENTS)
            && by().is_some_and(|by| s.opponents_of(player).contains(by)))
        || player_protection_giver(s, t, player, threat).is_some()
}

/// Whether one of `rules`, which change players, gives a protection from a quality, or one of
/// those in `mask`. Out of line, as [`makes`] is.
#[inline(never)]
fn gives_protection(t: &GameTable, rules: Rules, mask: PlayerRules) -> bool {
    rules.iter().any(|id| {
        let what = t.rule(id).what;
        matches!(what, Governed::PlayerProtection(_))
            || matches!(what, Governed::Player(changes) if changes.intersects(mask))
    })
}

/// The first permanent with a static ability in force that gives `player` a protection from a
/// quality that `accepts` takes, asked of the permanent, its controller and the protection.
#[cold]
#[inline(never)]
pub(crate) fn player_protection_maker<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    accepts: impl Fn(L::Slot, Seat, Protection) -> bool,
) -> Option<L::Slot> {
    let active = s.rules_for(player).common(t.rules_of(RuleKind::Player));
    // Most changes to players give none, and then no permanent is read.
    if !gives_protection(t, active, PlayerRules::default()) {
        return None;
    }
    let found = s.permanents_with_derived().find(|&(slot, derived)| {
        object_rules(s, t, slot).common(active).iter().any(|id| {
            let rule = t.rule(id);
            let Governed::PlayerProtection(from) = rule.what else {
                return false;
            };
            crate::filter::is_for(&rule.players, player, derived.controller)
                && (!s.any_abilities_lost() || maker_of(s, t, slot, id).is_some())
                && own_condition_holds(s, t, slot, id)
                && accepts(slot, derived.controller, from)
        })
    });
    found.map(|(slot, _)| slot)
}

/// The colors or the player that each resolved effect in force gives `player` protection from, which
/// it settled as it began ([`vellum_kernel::effects::Continuous::RuleBy`]), with the card of the effect.
#[cold]
#[inline(never)]
pub(crate) fn started_protections<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> impl Iterator<Item = (L::Card, ChosenValue<L>)> {
    // Of the changes to players themselves, only protection keeps a number.
    s.started_rule_sources(player, t.rules_of(RuleKind::Player))
        .map(|(card, kept)| (card, settled_protection::kept_value(kept)))
}

/// What gives `player` the protection from `threat`, which `by` controls, that
/// [`protected_from`] finds:
/// the first permanent whose static ability does, or else (as the error) the card of the first
/// resolved effect that does. Out of line: only a choice between that protection and another
/// prevention of damage asks.
#[cold]
#[inline(never)]
pub(crate) fn protection_giver<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    threat: Threat<L>,
    by: Option<Seat>,
) -> Option<Result<L::Slot, L::Card>> {
    let opponent = by.is_some_and(|by| s.opponents_of(player).contains(by));
    let mask = if opponent {
        PlayerRules::PROTECTION_FROM_EVERYTHING.union(PlayerRules::PROTECTION_FROM_OPPONENTS)
    } else {
        PlayerRules::PROTECTION_FROM_EVERYTHING
    };
    let active = s.rules_for(player).common(t.rules_of(RuleKind::Player));
    let gives =
        |id| matches!(t.rule(id).what, Governed::Player(changes) if changes.intersects(mask));
    let permanent = s.permanents_with_derived().find(|&(slot, derived)| {
        object_rules(s, t, slot).common(active).iter().any(|id| {
            gives(id)
                && crate::filter::is_for(&t.rule(id).players, player, derived.controller)
                && (!s.any_abilities_lost() || maker_of(s, t, slot, id).is_some())
                && own_condition_holds(s, t, slot, id)
        })
    });
    let found = permanent
        .map(|(slot, _)| Ok(slot))
        .or_else(|| player_protection_giver(s, t, player, threat));
    if found.is_some() {
        return found;
    }
    s.effects()
        .iter()
        .find_map(|effect| match (effect.affected, effect.payload) {
            (Affects::Player(who), Payload::Rule(id))
                if who == player && active.contains(id) && gives(id) =>
            {
                Some(Err(effect.source))
            }
            _ => None,
        })
}

/// Whether `player` has protection from each of their opponents, for showing it on them (see
/// [CR 702.16k]). One AND while no card in the game makes a change to players.
///
/// [CR 702.16k]: https://yawgatog.com/resources/magic-rules/#R70216k
#[inline]
pub fn protected_from_opponents<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    player_rule(s, t, player, PlayerRules::PROTECTION_FROM_OPPONENTS)
}

/// Whether a rule change in force says `player` can't gain life, for showing it on them (see
/// [CR 119.7]): "If an effect says that a player can't gain life, that player can't make an
/// exchange such that the player's life total would become higher". One AND while no card in the
/// game makes a change to players.
///
/// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
#[inline]
pub fn cant_gain_life<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    player_rule(s, t, player, PlayerRules::CANT_GAIN_LIFE)
}

/// The player's hand limit for cleanup (see [CR 514.1]): "if the active player's hand
/// contains more cards than their maximum hand size (normally seven), they discard
/// enough cards to reduce their hand size to that number."
///
/// [CR 514.1]: https://yawgatog.com/resources/magic-rules/#R5141
#[inline]
pub fn maximum_hand<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u32 {
    let unlimited = player_rule(s, t, player, PlayerRules::NO_MAXIMUM_HAND_SIZE);
    let changes = t.rules_of(RuleKind::MaximumHandSize);
    if changes.is_empty() {
        if unlimited {
            return u32::MAX;
        }
        return t.format().maximum_hand();
    }
    adjusted_hand(s, t, player, changes, unlimited)
}

/// See [CR 613.11]: "For example, effects may modify a player's maximum hand size ...
/// All other such effects are applied in timestamp order." The index has one bit per
/// rule, so count each permanent that makes the rule, including copies, separately. "You have no
/// maximum hand size" (`unlimited` where the player has such a change) takes its place in that
/// order: a later effect that sets a size sets one, and a later increase or reduction of no
/// maximum changes nothing.
/// Keep negative intermediate values (see [CR 107.1b]): "If a calculation or comparison
/// needs to use a negative value, it does so."
///
/// [CR 613.11]: https://yawgatog.com/resources/magic-rules/#R61311
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
#[cold]
#[inline(never)]
fn adjusted_hand<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    changes: Rules,
    unlimited: bool,
) -> u32 {
    let mut active = s.rules_for(player).common(changes);
    let normal = t.format().maximum_hand();
    if active.is_empty() {
        return if unlimited { u32::MAX } else { normal };
    }
    if unlimited {
        active = active.union(s.rules_for(player).common(t.rules_of(RuleKind::Player)));
    }
    let mut ordered = Vec::new();
    for (slot, derived) in s.permanents_with_derived() {
        for id in object_rules(s, t, slot).common(active).iter() {
            // "The chosen player" is the one this permanent chose as it entered (see CR 607.2d),
            // whoever controls it now: nobody if it chose none or that player left.
            let players = &t.rule(id).players;
            let applies = if matches!(players, vellum_card::Players::Chosen) {
                s.chosen_player(slot) == Some(player)
            } else {
                crate::filter::is_for(players, player, derived.controller)
            };
            if applies
                && (!s.any_abilities_lost() || maker_of(s, t, slot, id).is_some())
                && own_condition_holds(s, t, slot, id)
            {
                ordered.push((
                    s.object(slot).timestamp(),
                    id,
                    s.multiplicity(slot),
                    Some((slot, derived.controller)),
                ));
            }
        }
    }
    for effect in s.effects() {
        if let (Affects::Player(who), Payload::Rule(id)) = (effect.affected, effect.payload)
            && who == player
            && active.contains(id)
        {
            ordered.push((effect.timestamp, id, 1, None));
        }
    }
    vellum_kernel::sorting::by_key(&mut ordered, |&(timestamp, ..)| timestamp);
    // None while there is no maximum.
    let mut size = Some(i128::from(normal));
    for (_, id, copies, source) in ordered {
        let Governed::MaximumHandSize(change) = t.rule(id).what else {
            // "You have no maximum hand size", or another change to the player.
            if matches!(t.rule(id).what, Governed::Player(changes)
                if changes.contains(PlayerRules::NO_MAXIMUM_HAND_SIZE))
            {
                size = None;
            }
            continue;
        };
        match change {
            HandSize::Set(n) => size = Some(i128::from(n)),
            // The definition check gives it only to a static ability, which has a source.
            HandSize::SetTo(amount) => {
                let to = source.map_or(0, |(slot, you)| {
                    crate::interpret::amount_for(s, t, slot, you, *amount).unwrap_or(u32::MAX)
                });
                size = Some(i128::from(to));
            }
            HandSize::Plus(n) => {
                size = size.map(|size| size + i128::from(n) * i128::from(copies));
            }
            // The definition check gives it only to a static ability, which has a source. More
            // than fit in a number leave no hand at all.
            HandSize::SevenMinus(amount) => {
                let less = source.map_or(0, |(slot, you)| {
                    crate::interpret::amount_for(s, t, slot, you, *amount).unwrap_or(u32::MAX)
                });
                size = Some((7 - i128::from(less)).max(0));
            }
        }
    }
    size.map_or(u32::MAX, |size| {
        u32::try_from(size.max(0)).unwrap_or(u32::MAX)
    })
}

/// Whether a rule change in force for `player` lets them activate exhaust abilities as though
/// they haven't been activated. Its static ability holds only until the player begins to
/// activate one, which [`exhaust_begun`] counts (see [CR 702.177b]): "An effect may allow you to
/// take an action as long as you haven't activated an exhaust ability this turn." One AND while
/// no card in the game makes a change to players.
///
/// [CR 702.177b]: https://yawgatog.com/resources/magic-rules/#R702177b
#[inline]
pub(crate) fn exhausts_again<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    player_rule(s, t, player, PlayerRules::ACTIVATE_EXHAUST_AGAIN)
}

/// Whether a rule change in force for `player` lets them take the special action `ability` on a turn
/// that is not theirs: foretelling, which is theirs alone otherwise (see [CR 116.2h]): "A player may
/// take this action any time they have priority during their turn." One AND while no card in the
/// game makes a change to players.
///
/// [CR 116.2h]: https://yawgatog.com/resources/magic-rules/#R1162h
#[inline]
pub(crate) fn on_any_turn<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    ability: &vellum_card::Ability,
) -> bool {
    player_rule(s, t, player, PlayerRules::FORETELL_ANY_TURN) && ability.is_foretell()
}

/// Counts an ability of the object in `slot` that `player` begins to activate, a mana ability or not,
/// if the object is a card in a graveyard ([`Count::GraveyardActivations`]). It is counted before the
/// costs are paid, so a card that its own cost exiles still counts. In a game with no card that asks,
/// one load of the table.
#[inline]
pub(crate) fn graveyard_ability_begun<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> Result<(), crate::fixed::Full> {
    let count = Count::GraveyardActivations;
    if t.tally_place(count, vellum_card::Span::ThisTurn).is_some()
        && s.object(slot).zone() == vellum_card::Zone::Graveyard
    {
        s.count(t, count, player)?;
    }
    Ok(())
}

/// Counts an exhaust ability `player` begins to activate, a mana ability or not, in a game a card
/// of which asks (see [CR 702.177b]): "Such an effect allows that action only if you haven't begun
/// to activate an exhaust ability this turn." The rule changes in force are found again at once,
/// so that a mana ability paying for this one isn't activated again under such an effect.
///
/// [CR 702.177b]: https://yawgatog.com/resources/magic-rules/#R702177b
pub(crate) fn exhaust_begun<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<(), crate::fixed::Full> {
    use vellum_kernel::Number as _;
    let count = Count::ExhaustActivations;
    if t.tally_place(count, vellum_card::Span::ThisTurn).is_none() {
        return Ok(());
    }
    s.count_by(t, count, player, L::Count::ONE)?;
    crate::continuous::layers::rederive(s, t)
}

/// How many of `cards` draws `player` may make now. A rule change in force for them that says
/// they "can't draw cards" ([`PlayerRules::CANT_DRAW_CARDS`]) leaves them none. A rule change
/// that says they "can't draw more than one card each turn" ([`PlayerRules::ONE_DRAW_EACH_TURN`])
/// leaves them one draw while they have drawn no card this turn and none once they have, and the
/// other draws can't happen. Only a card actually drawn is counted, including one drawn before the
/// change began (see [CR 614.17a]): "'Can't' effects must exist before the appropriate event
/// occurs—they can't 'go back in time' and change something that's already happened." A draw that
/// can't happen can't be replaced (see [CR 614.17c]). One AND while no card in the game makes a
/// change to players.
///
/// [CR 614.17a]: https://yawgatog.com/resources/magic-rules/#R61417a
/// [CR 614.17c]: https://yawgatog.com/resources/magic-rules/#R61417c
#[inline]
pub(crate) fn draws_allowed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cards: L::Count,
) -> L::Count {
    if player_rule(s, t, player, PlayerRules::CANT_DRAW_CARDS) {
        use vellum_kernel::Number as _;
        L::Count::ZERO
    } else if player_rule(s, t, player, PlayerRules::ONE_DRAW_EACH_TURN) {
        one_draw_left(s, t, player, cards)
    } else {
        cards
    }
}

/// Whether a rule change in force for `player` says they can't draw cards or can't draw more
/// than one card each turn ([`draws_allowed`]). One AND while no card in the game makes a change
/// to players.
#[inline]
pub(crate) fn limits_draws<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    player_rule_any(
        s,
        t,
        player,
        PlayerRules::ONE_DRAW_EACH_TURN.union(PlayerRules::CANT_DRAW_CARDS),
    )
}

/// Brings the layer results up to date for [`limits_draws`] and [`draws_allowed`], which read
/// the rule changes in force from them: a draw can follow an instruction of the same resolution
/// that left them stale, as one that moves a permanent does. Reads nothing in a game
/// whose cards make no change to players.
#[inline]
pub(crate) fn settle_for_draws<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut crate::replacement::event::Sink<L>,
) -> Result<(), crate::fixed::Full> {
    if t.rules_of(RuleKind::Player).is_empty() {
        return Ok(());
    }
    crate::continuous::layers::refresh(s, t, sink)
}

/// [`draws_allowed`] for a player who can't draw more than one card each turn. Out of line:
/// only a game with that change in force comes here.
#[cold]
#[inline(never)]
fn one_draw_left<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cards: L::Count,
) -> L::Count {
    use vellum_kernel::Number as _;
    if s.counted(t, Count::CardsDrawn, vellum_card::Span::ThisTurn, player)
        .to_i64()
        >= 1
    {
        L::Count::ZERO
    } else {
        cards.min(L::Count::ONE)
    }
}

/// What the rule changes in force for `player` do with mana they would lose as a step or phase
/// ends, together (see [CR 500.5]): "Then any unspent mana left in a player's mana pool
/// empties." Nothing in a game whose cards never keep or replace that mana, which reads nothing
/// of the state.
///
/// [CR 500.5]: https://yawgatog.com/resources/magic-rules/#R5005
pub(crate) fn unspent_mana<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> UnspentMana {
    if !t.can(Capability::KeepsUnspentMana) {
        return UnspentMana::default();
    }
    (s.rules_for(player).common(t.rules_of(RuleKind::Player)))
        .iter()
        .fold(UnspentMana::default(), |all, id| {
            if let Governed::Player(changes) = t.rule(id).what {
                all.union(changes.unspent_mana())
            } else {
                all
            }
        })
}

/// Whether some of `player`'s unspent mana won't be lost as the step ends, for showing it on
/// them: kept mana, as firebending's (see CR 702.189a), or mana a rule change keeps or
/// makes another color instead ([`unspent_mana`]).
#[must_use]
pub fn keeps_unspent_mana<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    use vellum_kernel::Number as _;
    let p = s.player(player);
    if !p.kept_mana().is_empty()
        || (p.remembered_mana().iter()).any(|m| m.restriction.lasts_until_end_of_turn())
    {
        return true;
    }
    let rules = unspent_mana(s, t, player);
    ManaColor::ALL.into_iter().any(|color| {
        rules.after(color).is_some()
            && (!p.mana()[color].is_zero() || p.remembered_mana().iter().any(|m| m.color == color))
    })
}

/// Whether a rule change in force for `player` makes the change `which` to them. The card
/// table's set of changes to players is read first, so a game whose cards make none reads
/// nothing of the state.
#[inline]
fn player_rule<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, which: PlayerRules) -> bool {
    let of_kind = t.rules_of(RuleKind::Player);
    !of_kind.is_empty() && makes(t, s.rules_for(player).common(of_kind), which)
}

/// Whether a rule change in force for `player` makes any of the changes in `mask` to them, in
/// one pass over their changes: [`player_rule`] for several changes that a rule treats alike.
#[inline]
pub(crate) fn player_rule_any<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    mask: PlayerRules,
) -> bool {
    let of_kind = t.rules_of(RuleKind::Player);
    !of_kind.is_empty() && makes_any(t, s.rules_for(player).common(of_kind), mask)
}

/// Whether one of `rules`, which change players, makes the change `which`. Out of line: only a
/// game with such a change in force comes here.
#[inline(never)]
fn makes(t: &GameTable, rules: Rules, which: PlayerRules) -> bool {
    rules
        .iter()
        .any(|id| matches!(t.rule(id).what, Governed::Player(changes) if changes.contains(which)))
}

/// Whether one of `rules`, which change players, makes any change in `mask`. Out of line, as
/// [`makes`] is.
#[inline(never)]
fn makes_any(t: &GameTable, rules: Rules, mask: PlayerRules) -> bool {
    rules
        .iter()
        .any(|id| matches!(t.rule(id).what, Governed::Player(changes) if changes.intersects(mask)))
}

/// The rule changes for players among those the static abilities of the permanent in `slot`
/// make ([`object_rules`]).
#[inline]
pub(super) fn player_rules_of<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Rules {
    let own = s.definition(slot).player_rules(t);
    if t.can(Capability::Merges) {
        own.union(merged_rules(s, t, slot).common(t.player_rules()))
    } else {
        own
    }
}
