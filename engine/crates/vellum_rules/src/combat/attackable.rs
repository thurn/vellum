//! What one creature may attack, when a restriction keeps it from attacking some players. One
//! is [`vellum_card::Governed::AttackYouOrYourPlaneswalkers`], as "Each creature that's
//! enchanted by an Aura you control can't attack you or planeswalkers you control." says (see
//! [CR 508.1c]): "The active player checks each creature they control to see whether it's
//! affected by any restrictions (effects that say a creature can't attack, or that it can't
//! attack unless some condition is met)." A barred player and the planeswalkers they control
//! leave the creature's list of targets. A battle stays on it, whoever protects it, since the
//! restriction names no battle. "Can't attack you or a permanent you control"
//! ([`vellum_card::Governed::AttackYouOrYourPermanents`]) takes off the battles that player
//! controls too, whoever protects them. A resolved effect may say it of some creatures too, as Promise of
//! Loyalty's does.
//!
//! "They can't attack you or planeswalkers you control this turn."
//! ([`vellum_card::Governed::BeAttackedWithPlaneswalkers`]) is the same restriction on every
//! creature, started by a resolved effect on the player it protects. "Creatures can't attack you."
//! ([`vellum_card::Governed::PlayerBeAttacked`]) leaves out the planeswalkers. So does "Creatures
//! they control can't attack you this turn." ([`vellum_card::Governed::AttackYou`]), which is
//! started on the player whose creatures those are.
//!
//! "You can't attack that player this turn." ([`vellum_card::Governed::AttackPlayer`]) is started on
//! the player whose creatures can't attack, and names the other. "Each player may attack only the
//! nearest opponent in the last chosen direction and planeswalkers controlled by that opponent."
//! ([`vellum_card::Governed::AttackNearest`]) bars everyone else, and every battle ([`direction`]).
//!
//! The other is a restriction of the creature's own that asks about the defending player, as
//! "This creature can't attack unless defending player controls an Island." does. With more
//! than one defending player it is read for each (see CR 508.5, see CR 802.2a), and a player
//! it forbids leaves the list with their planeswalkers and the battles they protect. With one
//! defending player, such a creature is kept from attacking altogether
//! ([`rule_change::cant_attack`]).
//!
//! Only the declaration of attackers asks. A creature put onto the battlefield attacking may
//! attack a player it is barred from (see [CR 508.4c]).
//!
//! With costs to attack in force too, a creature barred from every target that is free has to
//! pay wherever it attacks ([`always_pays`]). It is then offered only while some target of its
//! own can be paid for, and no requirement makes it attack (see [CR 508.1d]): "If a creature
//! can't attack unless a player pays a cost, that player is not required to pay that cost". It
//! is not counted as the company of a creature that can't attack alone, so such an attack may
//! be refused though it could be paid, but is never left without a legal answer.
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 508.4c]: https://yawgatog.com/resources/magic-rules/#R5084c
//!
//! Implements: none. The combat module declares the rules of declaring attackers (CR 508.1).

use vellum_card::{Governed, Objects, Types};

mod possible;
pub(crate) use possible::note as note_possible_attackers;

use super::unattackable::{cant_be_attacked, declared_targets, keep_room, limits_possible};
use super::{attack_cost, battles, crowded, direction};
use crate::PlayerSet;
use crate::continuous::{combat_rules, rule_change};
use crate::decision::{OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, RuleKind, Rules, State};
use crate::table::GameTable;

/// The defending players a creature can't attack.
#[derive(Clone, Copy, Default)]
pub(crate) struct Barred {
    /// Those it can't attack, nor their planeswalkers.
    pub(crate) players: PlayerSet,
    /// Those of them whose protected battles it can't attack either.
    pub(crate) protectors: PlayerSet,
    /// Those of them whose permanents it can't attack at all: the battles they control too, whoever
    /// protects them.
    pub(crate) controllers: PlayerSet,
    /// Those it can't attack though it can attack their planeswalkers and the battles they
    /// protect: its owner, of a creature that "can't attack its owner", and each player of whom an
    /// effect says that "creatures can't attack you".
    pub(crate) alone: PlayerSet,
    /// Only players themselves may be attacked, not planeswalkers or battles (as
    /// [`Governed::AttackDespiteDefenderAgainst`] waives defender only against players).
    pub(crate) players_only: bool,
}

impl Barred {
    /// The players it can't attack, whether or not it can attack their planeswalkers.
    #[inline]
    pub(crate) fn unattackable(self) -> PlayerSet {
        self.players.union(self.alone)
    }

    /// Whether nothing is barred.
    #[inline]
    pub(crate) fn is_empty(self) -> bool {
        self.unattackable().is_empty() && self.protectors.is_empty() && !self.players_only
    }

    /// Whether each player it bars is barred with their planeswalkers, and nothing else is.
    fn bars_players_whole(self) -> bool {
        !self.players_only
            && self.alone.is_empty()
            && self
                .protectors
                .in_seat_order()
                .all(|p| self.players.contains(p))
    }

    /// Whether a planeswalker controlled by `controller` is barred.
    #[inline]
    pub(crate) fn bars_planeswalker(self, controller: Seat) -> bool {
        self.players_only || self.players.contains(controller)
    }

    /// Whether `battle` is barred.
    #[inline]
    pub(crate) fn bars_battle<L: Layout>(self, s: &State<L>, battle: L::Slot) -> bool {
        self.players_only
            || s.protector(battle)
                .is_some_and(|protector| self.protectors.contains(protector))
            || !self.controllers.is_empty() && self.controllers.contains(s.controller(battle))
    }

    /// Whether `target` is barred.
    #[inline]
    pub(crate) fn bars<L: Layout>(self, s: &State<L>, target: AttackTarget<L>) -> bool {
        match target {
            AttackTarget::Player(player) => self.unattackable().contains(player),
            AttackTarget::Planeswalker(walker) => self.bars_planeswalker(s.controller(walker)),
            AttackTarget::Battle(battle) => self.bars_battle(s, battle),
            AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => false,
        }
    }
}

/// Whom the creature in `slot` can't attack. Nobody, after one test, in a game with no card
/// that restricts attacking.
#[inline]
pub(crate) fn barred<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Barred {
    if t.rules_restricting_attacks().is_empty() {
        Barred::default()
    } else {
        barred_each_way(s, t, slot)
    }
}

/// [`barred`] in a game with a card that restricts attacking.
#[cold]
#[inline(never)]
fn barred_each_way<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Barred {
    let Barred {
        mut players,
        mut protectors,
        controllers,
        alone,
        players_only,
    } = barred_by_permanents(s, t, slot);
    let of_kind = t.rules_of(RuleKind::CantAttack);
    let defending = s.defending_players();
    if !of_kind.is_empty() && defending.count() > 1 {
        for player in defending.in_seat_order() {
            if rule_change::attack_forbidden(s, t, slot, player, of_kind) {
                players.insert(player);
                protectors.insert(player);
            }
        }
    }
    Barred {
        players,
        protectors,
        controllers,
        alone,
        players_only,
    }
}

/// The players that the creature in `slot` can't attack, nor their planeswalkers: those whose
/// permanents say so of it, and those a resolved effect protects from every creature
/// ([`RuleKind::PlayerCantBeAttacked`]). Also its owner, if it says that it can't
/// attack its owner. It can attack the battles any of them protects. Nobody, after two tests, in a game with no
/// card that says either.
#[inline]
pub(crate) fn barred_by_permanents<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Barred {
    let of_kind = t.rules_of(RuleKind::CantAttackYou);
    let mut barred = Barred::default();
    if !of_kind.is_empty() {
        let barring = combat_rules::players_barring(s, t, slot, of_kind);
        barred.players = barring.with_planeswalkers;
        barred.controllers = barring.with_permanents;
        barred.alone = barring.alone;
        barred_by_effects(s, t, slot, of_kind, &mut barred);
        barred_by_effects_on_controller(s, t, slot, of_kind, &mut barred);
        direction::bar_all_but_nearest(s, t, slot, of_kind, &mut barred);
    }
    let sheltering = t.rules_sheltering();
    if !sheltering.is_empty() {
        barred_by_effects_on_defenders(s, t, slot, sheltering, &mut barred);
    }
    let protecting = t.rules_of(RuleKind::PlayerCantBeAttacked);
    if !protecting.is_empty() {
        for player in s.defending_players().in_seat_order() {
            for id in s.rules_for(player).common(protecting).iter() {
                let what = t.rule(id).what;
                if matches!(what, Governed::PlayerBeAttacked) {
                    barred.alone.insert(player);
                } else if matches!(what, Governed::BeAttackedWithPlaneswalkers) {
                    // The third rule of this kind is of some planeswalkers alone, which
                    // `cant_be_attacked` reads.
                    barred.players.insert(player);
                }
            }
        }
    }
    if let Some(allowed) = combat_rules::partial_defender_waiver(s, t, slot) {
        for player in s.defending_players().in_seat_order() {
            if !allowed.contains(player) {
                barred.players.insert(player);
                barred.protectors.insert(player);
            }
        }
        barred.players_only = true;
    }
    if let Some(allowed) = combat_rules::limited_to(s, t, slot) {
        for player in s.defending_players().in_seat_order() {
            // "Your opponents and planeswalkers your opponents control": no battle.
            barred.protectors.insert(player);
            if !allowed.contains(player) {
                barred.players.insert(player);
            }
        }
    }
    barred
}

/// Adds to `barred` those whom resolved effects keep the creature in `slot` from attacking, as
/// "each of those creatures can't attack you or planeswalkers you control" does. Each effect keeps
/// the seat of its "you" ([`crate::state::Continuous::RuleBy`]), so the creature is barred from that
/// player whoever controls it by now.
#[cold]
#[inline(never)]
fn barred_by_effects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
    barred: &mut Barred,
) {
    let object = s.object_ref(slot);
    for id in s.effect_rules_on(object).common(of_kind).iter() {
        let permanents = matches!(t.rule(id).what, Governed::AttackYouOrYourPermanents(_));
        for seat in s.object_rule_numbers(object, Rules::NONE.with(id)) {
            if let Some(player) = seated(s, seat) {
                barred.players.insert(player);
                if permanents {
                    barred.controllers.insert(player);
                }
            }
        }
    }
}

/// The player at the seat an effect keeps as a number, if they are in the game still.
fn seated<L: Layout>(s: &State<L>, seat: u32) -> Option<Seat> {
    (s.players().in_seat_order())
        .find(|player| u32::try_from(player.index()).is_ok_and(|index| index == seat))
}

/// Adds to `barred` the defending players whom a resolved effect of their own protects from the
/// creature in `slot`, as "you can't be attacked except by creatures with flying" does: it is
/// started on that player and read of every creature, those that come later too (see CR 611.2c).
#[cold]
#[inline(never)]
fn barred_by_effects_on_defenders<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    sheltering: Rules,
    barred: &mut Barred,
) {
    for you in s.defending_players().in_seat_order() {
        for (id, _, words) in s.started_rules_worded(you, sheltering) {
            if let Governed::AttackYou(Objects::All { filter, .. }) = t.rule(id).what
                && filter.matches(s, t, slot, you, &words)
            {
                barred.alone.insert(you);
            }
        }
    }
}

/// Adds to `barred` those whom resolved effects on the controller of the creature in `slot` keep
/// it from attacking: `AttackYou` bars the player alone in `barred.alone`, while
/// `AttackYouOrYourPlaneswalkers` also bars planeswalkers they control in `barred.players`, and
/// `AttackYouOrYourPermanents` the battles they control too, in `barred.controllers`. `AttackPlayer`
/// bars the player it names in `barred.alone`. It is read of whoever controls the creature now (see
/// CR 611.2c).
#[cold]
#[inline(never)]
fn barred_by_effects_on_controller<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
    barred: &mut Barred,
) {
    for (id, seat, words) in s.started_rules_worded(s.controller(slot), of_kind) {
        if let Governed::AttackYou(Objects::All { filter, .. }) = t.rule(id).what
            && let Some(you) = seated(s, seat)
            && filter.matches(s, t, slot, you, &words)
        {
            barred.alone.insert(you);
        } else if let Governed::AttackYouOrYourPlaneswalkers(Objects::All { filter, .. }) =
            t.rule(id).what
            && let Some(you) = seated(s, seat)
            && filter.matches(s, t, slot, you, &words)
        {
            barred.players.insert(you);
        } else if let Governed::AttackYouOrYourPermanents(Objects::All { filter, .. }) =
            t.rule(id).what
            && let Some(you) = seated(s, seat)
            && filter.matches(s, t, slot, you, &words)
        {
            barred.players.insert(you);
            barred.controllers.insert(you);
        } else if let Governed::AttackPlayer(_) = t.rule(id).what
            && let Some(attacked) = seat.checked_sub(1).and_then(|seat| seated(s, seat))
        {
            // The entry keeps one more than the seat of the player who can't be attacked.
            barred.alone.insert(attacked);
        }
    }
}

/// Whether a creature that `barred` describes may attack `player` or a planeswalker they control.
/// Only a creature that can't attack a player alone ([`Barred::alone`]) looks for a planeswalker.
pub(crate) fn may_attack_player_or_walker<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    barred: Barred,
    player: Seat,
) -> bool {
    !barred.players.contains(player)
        && (!barred.alone.contains(player)
            || (!barred.players_only
                && s.permanents_with_derived().any(|(slot, d)| {
                    d.controller == player
                        && d.types.contains(Types::PLANESWALKER)
                        && !super::cant_be_attacked(s, t, slot)
                })))
}

/// Whether some battle is left to attack for a creature that can attack no player, of those that
/// `barred` leaves it and whose protector `may_face` accepts.
#[cold]
#[inline(never)]
pub(crate) fn battle_left<L: Layout>(
    s: &State<L>,
    barred: Barred,
    may_face: impl Fn(Seat) -> bool,
) -> bool {
    s.permanents_with_derived().any(|(slot, d)| {
        d.types.contains(Types::BATTLE)
            && battles::attackable(s, slot)
            && !barred.bars_battle(s, slot)
            && s.protector(slot).is_some_and(&may_face)
    })
}

/// Removes from `targets`, what a creature could attack, what `attacker` is barred from.
#[inline]
pub(super) fn keep_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if limits_possible(t) {
        keep_room(s, t, attacker, targets);
    }
    let barred = barred(s, t, attacker);
    if barred.is_empty() {
        Ok(())
    } else {
        remove(s, barred, targets)
    }
}

/// [`keep_targets`] for a creature some player bars.
#[cold]
#[inline(never)]
fn remove<L: Layout>(
    s: &State<L>,
    barred: Barred,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for &opt in targets.as_slice() {
        let target = if let Opt::AttackPlayer(player) = opt {
            Some(AttackTarget::Player(player))
        } else if let Opt::Defender(Some(slot)) = opt {
            Some(battles::attacked(s, slot))
        } else {
            // `Opt::Defender(None)`, the one defending player.
            s.defending_players().sole().map(AttackTarget::Player)
        };
        if target.is_none_or(|target| !barred.bars(s, target)) {
            kept.push(opt)?;
        }
    }
    *targets = kept;
    Ok(())
}

/// Whether the creature in `slot` may join the band of `first`, a declared attacker, and so
/// attack what it attacks (see CR 702.22d: "All creatures in an attacking band must attack the
/// same player, planeswalker, or battle.").
pub(super) fn may_join<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    first: L::Slot,
) -> bool {
    if limits_possible(t)
        && let Some(AttackTarget::Planeswalker(walker)) = s.object(first).attack_target()
        && cant_be_attacked(s, t, walker)
    {
        return false;
    }
    if crowded::possible(t)
        && let Some(AttackTarget::Player(player)) = s.object(first).attack_target()
        && crowded::player_room(s, t, player) == Some(0)
    {
        return false;
    }
    let barred = barred(s, t, slot);
    if barred.is_empty() {
        return true;
    }
    s.object(first)
        .attack_target()
        .is_none_or(|target| !barred.bars(s, target))
}

/// What the creature in `slot` may attack, whatever that costs.
pub(super) fn targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    targets_of(s, t, barred(s, t, slot))
}

/// What a creature that `barred` describes may attack.
fn targets_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    barred: Barred,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut targets = declared_targets(s, t)?;
    remove(s, barred, &mut targets)?;
    Ok(targets)
}

/// Whether the creature in `slot` owes a cost of its own wherever it attacks: for itself, for its
/// counters ([`vellum_card::Governed::AttackTaxPerCounter`]), or because it is barred from some
/// player and each target it has left costs something, a planeswalker that a cost names among them.
/// With one defending player the last is false of a creature barred from that player and their
/// planeswalkers alike: it has at most a battle left, which costs nothing to attack. One that is
/// barred from the player alone, or from battles, is asked about each target it has left.
pub(super) fn always_pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<bool, Full> {
    if !combat_rules::combat_cost_on(s, t, slot)?.is_zero() {
        return Ok(true);
    }
    let barred = barred(s, t, slot);
    let owes_no_tax = !owes_for_counters(s, t, slot);
    if owes_no_tax
        && (barred.is_empty()
            || t.rules_of(RuleKind::AttackCost).is_empty()
            || (barred.bars_players_whole() && s.defending_players().count() < 2))
    {
        return Ok(false);
    }
    for &opt in targets_of::<L>(s, t, barred)?.as_slice() {
        let target = attack_cost::target_of(s, opt);
        if combat_rules::attacks_for_free(s, t, slot, target)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether attacking some defending player costs the creature in `slot` mana for its counters, or
/// attacking anything costs every creature mana.
pub(super) fn owes_for_counters<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    combat_rules::owes_apart(s, t, slot)
}

/// Whether the active player can pay for the creature in `slot`, one that [`always_pays`] or whose
/// only free target has room for few attackers, to attack some target it may, with the creatures attacking already.
#[cold]
#[inline(never)]
pub(super) fn payable<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Result<bool, Full> {
    let mut targets = targets_of::<L>(s, t, barred(s, t, slot))?;
    attack_cost::keep_targets_payable_for(s, t, slot, &mut targets)?;
    Ok(!targets.as_slice().is_empty())
}

/// Whether the active player can pay for the creature in `slot` to attack some target it may beside the
/// creatures attacking already, when some of them, or it, tap another creature for their cost.
#[cold]
#[inline(never)]
pub(super) fn pays_beside_tapped<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<bool, Full> {
    for &target in targets(s, t, slot)?.as_slice() {
        if attack_cost::pays_for_one(s, t, slot, attack_cost::target_of(s, target))? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the creature in `slot` costs mana of its own to attack with ([`combat_rules::combat_cost_on`],
/// [`combat_rules::tax_per_counter`]) that the active player can't pay beside the attackers already
/// chosen.
pub(super) fn cant_pay<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    (combat_rules::combat_cost_on_possible(t) || combat_rules::tax_per_counter_possible(t))
        && always_pays(s, t, slot).is_ok_and(|pays| pays)
        && payable(s, t, slot).is_ok_and(|payable| !payable)
}
