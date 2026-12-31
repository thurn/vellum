//! The rules the permanents' static abilities change for each player, found after every
//! layer has applied.
//!
//! Implements: CR 613.11

use vellum_kernel::PlayerSet;
use vellum_kernel::derive::Rederive;
use vellum_kernel::listener::changes_player_rules;

use crate::bitboard::Bitboard;
use crate::card::{AbilityIx, AbilityKind, Objects, Players, Types};
use crate::definition::Definition;
use crate::ids::Seat;
use crate::layout::{Layout, PerPlayer, Table};
use crate::replacement::event::{Listens, Replaces};
use crate::state::{AbilityMask, AttackTarget, Derived, Rules, State};
use crate::table::{Capability, GameTable};

/// The kinds of events permanents listen to or replace, leaving out those that `rows`
/// says lost every ability.
pub(crate) fn listening<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rows: &[Derived<L>],
) -> (Listens, Replaces) {
    scan_listening(
        s,
        t,
        |i| { rows[i].lost } == L::AbilityMask::ALL,
        |_, _, _, _| {},
    )
}

/// Folds the event masks while letting the caller read player rules from the same face.
#[allow(
    clippy::inline_always,
    reason = "removes the callbacks when the caller needs no rule or ability-loss checks"
)]
#[inline(always)]
fn scan_listening<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    lost_all: impl Fn(usize) -> bool,
    mut rules_of: impl FnMut(usize, Definition<L>, Replaces, bool),
) -> (Listens, Replaces) {
    let merges = t.can(Capability::Merges);
    let mut masks = (Listens::NONE, Replaces::NONE);
    for (i, &slot) in s.battlefield().iter().enumerate() {
        // A permanent that lost all its abilities contributes nothing (CR 613.1f).
        if lost_all(i) {
            continue;
        }
        let what = s.definition(slot);
        let replaces = what.may_replace(t);
        rules_of(i, what, replaces, merges);
        masks = (masks.0 | what.may_listen(t), masks.1 | replaces);
        if merges {
            masks = super::merged::masks(s, t, slot, masks);
        }
    }
    masks
}

/// The rules the permanents' static abilities change for each player, by seat, with those
/// the players' emblems change ([`super::emblems::player_rules`]) ([CR 613.11]): "Some
/// continuous effects affect game rules rather than objects. ... These effects are applied after
/// all other continuous effects have been applied." So control is settled: "each opponent" and
/// "you" in such an ability are read for the permanent's controller as layer 2 left it (see [CR 109.5]:
/// "For a static ability, this is the current controller of the object it's on."). A face-down
/// permanent has no abilities (see [CR 708.2]), which its copiable values answer for.
///
/// Reads these rules while collecting the battlefield's listening and replacement masks.
///
/// [CR 613.11]: https://yawgatog.com/resources/magic-rules/#R61311
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
/// [CR 708.2]: https://yawgatog.com/resources/magic-rules/#R7082
#[inline(never)]
pub(super) fn listening_and_rules<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
) -> ((Listens, Replaces), PerPlayer<L, Rules>) {
    let mut rules = Table::filled(Rules::NONE);
    let masks = scan_listening(
        s,
        t,
        |i| { s.rows()[i].lost } == L::AbilityMask::ALL,
        |i, what, replaces, merges| {
            if replaces.changes_player_rules() {
                let made = what.player_rules(t);
                if !made.is_empty() {
                    player_rules_of(s, t, i, what, false, made, &mut rules);
                }
            }
            if merges && s.has_text_beyond_face(s.battlefield()[i]) {
                merged_player_rules(s, t, i, &mut rules);
            }
        },
    );
    if t.can(Capability::EmblemStatics) {
        super::emblems::player_rules(s, t, &mut rules);
    }
    (masks, rules)
}

/// The rules in force from faces selected with the event masks before any layers applied.
/// This set is sufficient when no ability was removed. Only the settled controller and
/// the ability's condition can affect which players it applies to now (CR 613.11).
#[inline]
pub(super) fn of_makers<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    makers: Bitboard<L::Slot>,
) -> PerPlayer<L, Rules> {
    if makers.is_empty() && !t.can(Capability::EmblemStatics) {
        return Table::filled(Rules::NONE);
    }
    rules_of_makers(s, t, makers)
}

#[cold]
#[inline(never)]
fn rules_of_makers<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    makers: Bitboard<L::Slot>,
) -> PerPlayer<L, Rules> {
    let merges = t.can(Capability::Merges);
    // Player rules are joined by set union, so the order of the permanents is immaterial.
    let mut rules = makers
        .one_per_stack()
        .fold(Table::filled(Rules::NONE), |mut rules, slot| {
            let i = s
                .battlefield_position(slot)
                .expect("a battlefield rule maker");
            let what = s.definition(slot);
            let made = what.player_rules(t);
            if !made.is_empty() {
                player_rules_of(s, t, i, what, false, made, &mut rules);
            }
            if merges && s.has_text_beyond_face(slot) {
                merged_player_rules(s, t, i, &mut rules);
            }
            rules
        });
    if t.can(Capability::EmblemStatics) {
        super::emblems::player_rules(s, t, &mut rules);
    }
    rules
}

/// Adds to `rules` those that the faces of the cards under the merged permanent at
/// battlefield position `i` change, if it is one: a merged permanent has every ability of
/// each card that represents it (see [CR 702.140e]). Out of line: only a copy in a game with a
/// card that merges comes here.
///
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
#[inline(never)]
fn merged_player_rules<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    i: usize,
    rules: &mut PerPlayer<L, Rules>,
) {
    // No change of a rule is a mana ability.
    if { s.rows()[i].lost }.beyond_mana() {
        return;
    }
    let slot = s.battlefield()[i];
    for (card, face) in s.text_values(slot).merged_faces(t) {
        let what = Definition::of_face(card, face);
        let made = what.player_rules(t);
        if !made.is_empty() {
            player_rules_of(s, t, i, what, true, made, rules);
        }
    }
}

/// Adds to `rules` those that the abilities granted to permanents change for each player, as
/// "Equipped creature has 'You can't lose the game ...'" gives one to the creature. An ability
/// granted in layer 6 is on no face, and a permanent that lost its abilities afterwards doesn't have
/// it (see CR 613.1f). "You" is the controller of the permanent that has it (see [CR 109.5]), whoever
/// controls what grants it. Out of line: only a game with a card that grants one comes here.
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
#[cold]
#[inline(never)]
pub(super) fn add_granted<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    rules: &mut PerPlayer<L, Rules>,
) {
    for (k, row) in s.grant_rows().iter().enumerate() {
        let Some(ability) = (row.ability(t)).filter(|&a| changes_player_rules(a)) else {
            continue;
        };
        let Some((rule, id)) = (ability.rule()).and_then(|rule| Some((rule, t.rule_id(rule)?)))
        else {
            continue;
        };
        for (permanent, &slot) in (s.rows().iter().zip(s.battlefield()))
            .filter(|(permanent, _)| permanent.granted.has_row(k))
        {
            crate::coverage::hit(ability);
            let found = found_among(s, &rule.players, permanent.controller, Some(slot), s.rows());
            for player in s.players().in_seat_order() {
                if rule_applies(s, t, &rule.players, player, permanent.controller, found) {
                    rules[player.index()] = rules[player.index()].with(id);
                }
            }
        }
    }
}

/// Whether a rule change for `players`, made by a static ability `controller` controls, applies to
/// `player` now: [`filter::is_for`], or "each opponent who attacked you or a planeswalker you
/// control this turn". An opponent may become one of those as they declare attackers, which marks
/// the layer results stale (`vellum_kernel`'s `Tallies::in_layers`). `found` are the players that
/// only the caller can find ([`found_among`]): "defending player", "each opponent who controls more
/// [type] than you", and "a player who controls more permanents than each other player".
#[inline]
pub(crate) fn rule_applies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    players: &Players,
    player: Seat,
    controller: Seat,
    found: PlayerSet,
) -> bool {
    if matches!(players, Players::OpponentsWhoAttackedYou) {
        s.attackers_of(t, controller).contains(player)
    } else if let Players::OpponentsWho(deed) = *players {
        s.opponents_who(t, controller, deed).contains(player)
    } else if matches!(
        players,
        Players::DefendingPlayer
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::ControllerOf(Objects::AttachedTo)
    ) {
        found.contains(player)
    } else {
        s.is_for(players, player, controller)
    }
}

/// The players that a rule change for `players` is for, where the permanents' controllers and types
/// say it: whom the creature in `slot` attacks, for "defending player" ([`attacked_by`]), or the
/// opponents of `controller` who control more ([`more_than`]), or the player who controls the most
/// ([`with_most`]). Nobody for a rule for other players,
/// and nobody attacked for an emblem, which has no `slot`. The permanents are read from `rows`, one
/// for each in battlefield order: those the layers have just settled, before the results are stored,
/// or the stored ones.
#[inline]
pub(super) fn found_among<L: Layout>(
    s: &State<L>,
    players: &Players,
    controller: Seat,
    slot: Option<L::Slot>,
    rows: &[Derived<L>],
) -> PlayerSet {
    if matches!(players, Players::DefendingPlayer) {
        slot.and_then(|slot| {
            attacked_by(s, slot, &|permanent| {
                (s.battlefield_position(permanent)).map(|i| rows[i].controller)
            })
        })
        .map_or(PlayerSet::NOBODY, PlayerSet::only)
    } else if let Players::OpponentsControllingMore(types) = *players {
        more_than(s, controller, types, rows)
    } else if matches!(players, Players::ControllingMostPermanents) {
        with_most(s, rows)
    } else if matches!(players, Players::ControllerOf(Objects::AttachedTo)) {
        // See CR 109.4: "Only objects on the stack or on the battlefield have a controller."
        slot.and_then(|slot| s.object(slot).attached_to())
            .and_then(|host| s.battlefield_position(host))
            .map_or(PlayerSet::NOBODY, |i| PlayerSet::only(rows[i].controller))
    } else {
        PlayerSet::NOBODY
    }
}

/// [`rule_applies`] once the layer results are stored, for a static ability of the permanent
/// `maker`, given with its controller, whose effect `player` doesn't ignore.
pub(crate) fn rule_of_permanent_applies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    players: &Players,
    player: Seat,
    maker: (L::Slot, Seat),
) -> bool {
    let (slot, controller) = maker;
    // A player ignores the effect of this one permanent (see CR 116.2d).
    if crate::game::ignoring::ignores(s, t, slot, player) {
        return false;
    }
    let found = found_among(s, players, controller, Some(slot), s.layer_results());
    rule_applies(s, t, players, player, controller, found)
}

/// [`Players::OpponentsControllingMore`] once the layer results are stored.
pub(crate) fn controlling_more<L: Layout>(s: &State<L>, you: Seat, types: Types) -> PlayerSet {
    more_than(s, you, types, s.layer_results())
}

/// Each opponent of `you` who controls more permanents of any of `types` than `you`, each compared
/// alone, by the layer results `rows`, one for each permanent in battlefield order. A stack of equal
/// tokens counts as many as it stands for.
#[cold]
#[inline(never)]
fn more_than<L: Layout>(s: &State<L>, you: Seat, types: Types, rows: &[Derived<L>]) -> PlayerSet {
    let count = |player: Seat| {
        (rows.iter().zip(s.battlefield()))
            .filter(|(row, _)| row.controller == player && row.types.intersects(types))
            .fold(0u64, |n, (_, &slot)| n.saturating_add(s.multiplicity(slot)))
    };
    let yours = count(you);
    s.opponents_of(you).filter(|player| count(player) > yours)
}

/// [`Players::ControllingMostPermanents`] once the layer results are stored.
pub(crate) fn controlling_most<L: Layout>(s: &State<L>) -> PlayerSet {
    with_most(s, s.layer_results())
}

/// The player who controls more permanents than each other player, by the layer results `rows`, one
/// for each permanent in battlefield order, or nobody where two or more are tied for the most. A
/// stack of equal tokens counts as many as it stands for, and a phased-out permanent has no row.
#[cold]
#[inline(never)]
fn with_most<L: Layout>(s: &State<L>, rows: &[Derived<L>]) -> PlayerSet {
    let mut counts = [0u64; Seat::MAX];
    for (row, &slot) in rows.iter().zip(s.battlefield()) {
        let count = &mut counts[row.controller.index()];
        *count = count.saturating_add(s.multiplicity(slot));
    }
    let most = (s.players().in_seat_order())
        .map(|player| counts[player.index()])
        .max()
        .unwrap_or(0);
    let tied = s.players().filter(|player| counts[player.index()] == most);
    tied.sole().map_or(PlayerSet::NOBODY, PlayerSet::only)
}

/// The defending player of the attacking creature in `slot` (see CR 508.5): whom it attacks, who
/// controls the planeswalker or protects the battle it attacks, or who controlled the
/// planeswalker that it was attacking and that has left combat. Nobody for a creature that
/// isn't attacking. `controller` says who controls a permanent.
#[cold]
#[inline(never)]
pub(super) fn attacked_by<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    controller: &dyn Fn(L::Slot) -> Option<Seat>,
) -> Option<Seat> {
    match s.object(slot).attack_target()? {
        AttackTarget::Player(player) | AttackTarget::RemovedPlaneswalker(player) => Some(player),
        AttackTarget::Planeswalker(walker) => controller(walker),
        AttackTarget::Battle(battle) => s.protector(battle),
        // Of a battle that has left combat, only a game with one defending player still says whose
        // it was.
        AttackTarget::Removed => s.defending_players().sole(),
    }
}

/// Adds to `rules` the rules that `what`, the face of the permanent at battlefield position
/// `i` or, if `merged`, of a card under it, changes for each player, of those in `made`.
// Always inline: the scan above calls it for every permanent with such a rule, as the
// rollout benchmark's recomputes do, and left out of line it costs a call each.
#[allow(clippy::inline_always)]
#[inline(always)]
#[allow(
    clippy::disallowed_methods,
    reason = "the layers read a permanent's printed face up, by each ability's place on it"
)]
fn player_rules_of<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    i: usize,
    what: Definition<L>,
    merged: bool,
    made: Rules,
    rules: &mut PerPlayer<L, Rules>,
) {
    let controller = s.rows()[i].controller;
    for (ability, n) in what.face(t).abilities.iter().zip(0..) {
        let (AbilityKind::Static, Some(rule)) = (ability.kind(), ability.rule()) else {
            continue;
        };
        // A permanent that lost the ability changes no rule (CR 613.1f).
        let has = if merged {
            super::merged::has_so_far(s, i)
                && crate::objects::designation::available(s, t, s.battlefield()[i], ability)
        } else {
            s.has_ability_so_far(i, AbilityIx::new(n))
        };
        if !has {
            continue;
        }
        // The card table has numbered every rule change its cards name.
        let Some(id) = t.rule_id(rule).filter(|&id| made.contains(id)) else {
            continue;
        };
        // See CR 611.3a: the effect "applies at any given moment to whatever its text indicates."
        // A condition the layers don't read is asked by whoever reads the permission
        // ([`crate::continuous::rule_change::permissions`]).
        let mut asked_later = false;
        if let Some(condition) = ability.condition() {
            asked_later = t.rule_condition(id).is_some() || t.rule_conditions_differ(id);
            if !asked_later && !super::apply::holds_after_layers(s, t, i, condition) {
                continue;
            }
        }
        // The rule is in force for those players from here: the ability did what it
        // says, as one that changes a permanent does as its layer applies.
        if !asked_later {
            crate::coverage::hit(ability);
        }
        let found = found_among(
            s,
            &rule.players,
            controller,
            Some(s.battlefield()[i]),
            s.rows(),
        );
        // Each player's set is a union: the order they are met in is nothing.
        for player in s.players().in_seat_order() {
            // See CR 303.4b: "The object or player an Aura is attached to is called enchanted."
            let applies = if rule.players == Players::Enchanted {
                s.object(s.battlefield()[i]).enchanted_player() == Some(player)
            } else if rule.players == Players::Chosen {
                s.chosen_player(s.battlefield()[i]) == Some(player)
            } else {
                rule_applies(s, t, &rule.players, player, controller, found)
            };
            if applies {
                rules[player.index()] = rules[player.index()].with(id);
            }
        }
    }
}
