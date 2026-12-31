//! Targets that one instance of the word "target" restricts by who has the targets before
//! them: "up to two target cards from a single graveyard" ([`TargetSpec::same_owner`]) and
//! "for each opponent, up to one target ... that player controls" ([`TargetSpec::per`]). Also by
//! the card types of an earlier target: "that shares a card type with it"
//! ([`TargetSpec::shares_card_type_with`]), and by its mana value: "with equal or lesser mana
//! value" ([`TargetSpec::at_most_target`]). Each is part of what makes a target legal, so it is
//! applied as each target is chosen (see [CR 601.2c]).
//!
//! Everything here is out of line and runs only for a spec with such a restriction.
//!
//! Implements: none. Applies the parent module's rules to one kind of restriction.
//!
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
//! [`TargetSpec::same_owner`]: vellum_card::TargetSpec::same_owner
//! [`TargetSpec::per`]: vellum_card::TargetSpec::per
//! [`TargetSpec::shares_card_type_with`]: vellum_card::TargetSpec::shares_card_type_with
//! [`TargetSpec::at_most_target`]: vellum_card::TargetSpec::at_most_target

use vellum_card::{CounterKind, PerPlayer, Players, SpecIx, Stat, TargetSpec, Types};
use vellum_kernel::Number as _;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{ObjectRef, StackEntry, State, Target, TargetPlace, Zone, ZoneKey, placed};
use crate::table::GameTable;

use super::TargetSet;

/// Whether `spec` restricts a target by the targets before it.
#[inline]
pub(in crate::casting) const fn restricts(spec: &TargetSpec) -> bool {
    spec.same_owner
        || !matches!(spec.per, PerPlayer::No)
        || spec.owned_by_target.is_some()
        || spec.attached_to_target.is_some()
        || spec.controlled_by_opponent_of_target.is_some()
        || spec.follows().is_some()
}

/// Whether one of `specs` must be chosen and follows another ([`TargetSpec::follows`]), so that
/// the earlier one is offered only what leaves it a choice ([`pairable`], [`narrow_shared`]).
/// The two need not be "another target": Searing Blaze's creature may be the planeswalker.
#[inline]
pub(super) fn followed(specs: &[TargetSpec]) -> bool {
    specs.len() > 1 && (specs.iter()).any(|spec| spec.follows().is_some() && spec.required() > 0)
}

/// The object chosen for the spec `of` of `entry`, while it is still that object.
fn chosen_object<L: Layout>(s: &State<L>, entry: &StackEntry<L>, of: u8) -> Option<L::Slot> {
    placed(entry.targets.as_slice())
        .filter(|&(_, target)| target.spec().index() == usize::from(of))
        .find_map(|(_, target)| target.as_object().filter(|&object| s.is_current(object)))
        .map(|object| object.slot)
}

/// Whether the permanent `object` is attached to the object chosen for the spec `of`
/// ([`TargetSpec::attached_to_target`]). This asks only that it is the same object; the check
/// on resolution also asks that it is still a legal target (see CR 608.2b).
pub(super) fn attached_to_chosen<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
    of: u8,
    object: L::Slot,
) -> bool {
    chosen_object(s, entry, of).is_some_and(|host| s.object(object).attached_to() == Some(host))
}

/// Whether an opponent of the player chosen for the spec `of` controls the permanent `object`
/// ([`TargetSpec::controlled_by_opponent_of_target`]). True where nothing says who that was.
pub(super) fn opposing_chosen<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
    of: u8,
    object: L::Slot,
) -> bool {
    chosen_controller(s, entry, of)
        .is_none_or(|player| s.opponents_of(player).contains(s.controller(object)))
}

/// "That player" of the spec `of` of `entry`: the player chosen for it, or the controller of
/// the object chosen for it, as it is now, or as it last existed once it has left (see
/// CR 608.2h).
fn chosen_controller<L: Layout>(s: &State<L>, entry: &StackEntry<L>, of: u8) -> Option<Seat> {
    let (_, target) = placed(entry.targets.as_slice())
        .find(|&(_, target)| target.spec().index() == usize::from(of))?;
    if let Some(player) = target.as_player() {
        return Some(player);
    }
    let chosen = target.as_object()?;
    if s.is_current(chosen) {
        Some(s.controller(chosen.slot))
    } else {
        s.last_known(chosen).map(|row| row.derived.controller)
    }
}

/// Whether the permanent `object` is controlled by "that player" of the spec `of`
/// ([`TargetSpec::controlled_by_target`]). True where nothing says
/// who that was.
pub(super) fn controlled_as_chosen<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
    of: u8,
    object: L::Slot,
) -> bool {
    chosen_controller(s, entry, of).is_none_or(|player| s.controller(object) == player)
}

/// The card types of `types` that "shares a card type with it" counts: all of them, or only
/// those "those types" names ([`TargetSpec::shares_among`]).
fn counted(types: Types, among: Option<Types>) -> Types {
    among.map_or(types, |among| types.intersection(among))
}

/// Whether the permanent `object` has a card type of the permanent chosen for the spec `of`
/// ([`TargetSpec::shares_card_type_with`]), as that permanent is now, or as it last existed once
/// it has left (see CR 608.2h). True where nothing says what that was.
///
/// See CR 205.2b: "Some objects have more than one card type (for example, an artifact
/// creature). Such objects satisfy the criteria for any effect that applies to any of their
/// card types."
#[cold]
#[inline(never)]
pub(super) fn shares_type_with_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    (of, among): (u8, Option<Types>),
    object: L::Slot,
) -> bool {
    let chosen = placed(entry.targets.as_slice())
        .find(|&(_, target)| target.spec().index() == usize::from(of))
        .and_then(|(_, target)| target.as_object());
    (chosen.and_then(|chosen| types_now_or_last(s, t, chosen)))
        .is_none_or(|types| s.types(t, object).intersects(counted(types, among)))
}

/// Whether the permanent chosen for the spec `of` blocked the creature `object` this turn
/// ([`TargetSpec::blocked_this_turn_by_target`]). `or_gone` if that permanent has left, which took
/// what it blocked with it: a creature chosen before that was blocked by it all the same (see
/// CR 608.2b), and one that is chosen only now is not known to have been.
#[cold]
#[inline(never)]
pub(super) fn blocked_by_chosen<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
    of: u8,
    object: L::Slot,
    or_gone: bool,
) -> bool {
    chosen_object(s, entry, of).map_or(or_gone, |blocker| blocked(s, blocker, object))
}

/// Whether the permanent in `blocker` blocked the creature in `attacker` this turn.
pub(super) fn blocked<L: Layout>(s: &State<L>, blocker: L::Slot, attacker: L::Slot) -> bool {
    s.blocked_this_turn_by(s.object_ref(blocker))
        .contains(attacker)
}

/// The card types that `object` has, or had as it last existed once it has left (see CR 608.2h).
pub(super) fn types_now_or_last<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    object: ObjectRef<L>,
) -> Option<Types> {
    if s.is_current(object) {
        Some(s.types(t, object.slot))
    } else {
        s.last_known(object).map(|row| row.derived.types)
    }
}

/// Whether the number `stat` of the permanent `object`, its mana value or power, is at most that
/// of the permanent chosen for the spec `of` ([`TargetSpec::at_most_target`]), as that permanent
/// is now, or as it last existed once it has left (see CR 608.2h). True where nothing says what
/// that was.
///
/// See CR 608.2b: "Other changes to the game state may cause a target to no longer be legal; for
/// example, its characteristics may have changed".
#[cold]
#[inline(never)]
pub(super) fn at_most_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    (stat, of): (Stat, u8),
    object: L::Slot,
) -> bool {
    let chosen = placed(entry.targets.as_slice())
        .find(|&(_, target)| target.spec().index() == usize::from(of))
        .and_then(|(_, target)| target.as_object());
    let most = chosen.and_then(|chosen| {
        if s.is_current(chosen) {
            Some(s.filter_stat(t, chosen.slot, stat))
        } else if stat == Stat::Power {
            s.last_known(chosen).map(|row| row.derived.power.to_i64())
        } else {
            super::amounts::mana_value_of(s, t, chosen).and_then(|value| value.try_into().ok())
        }
    });
    most.is_none_or(|most| s.filter_stat(t, object, stat) <= most)
}

/// Takes out of `set`, the options of the spec at `ix`, the players who control no permanent
/// for a later spec of "that player controls" ([`TargetSpec::controlled_by_target`]), and the
/// permanents that leave a later spec that follows this one ([`TargetSpec::follows`]) nothing
/// else to choose, so that the spell is never left with a target it can't choose. A later spec
/// of "up to one" may choose nothing, so it takes nobody out.
#[cold]
#[inline(never)]
pub(super) fn narrow_shared<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    specs: &[TargetSpec],
    ix: usize,
    candidates: impl Fn(&TargetSpec) -> TargetSet<L>,
    set: &mut TargetSet<L>,
) {
    for spec in specs {
        if spec.follows().map(usize::from) == Some(ix) && spec.required() > 0 {
            let others = candidates(spec).objects;
            set.objects = set.objects.filter(|slot| pairs(s, t, spec, others, slot));
            set.players = set.players.filter(|player| controls(s, others, player));
        }
    }
}

/// Whether `others` has a permanent that `player` controls.
fn controls<L: Layout>(s: &State<L>, others: Bitboard<L::Slot>, player: Seat) -> bool {
    !others
        .filter(|other| s.controller(other) == player)
        .is_empty()
}

/// Whether `player` controls at least `needed` of `others`, each token of a stack being one.
fn controls_all<L: Layout>(
    s: &State<L>,
    others: Bitboard<L::Slot>,
    player: Seat,
    needed: u64,
) -> bool {
    s.each_token(others.filter(|other| s.controller(other) == player))
        .count()
        >= needed
}

/// Whether `others`, the options of `spec`, has a permanent that `spec` can choose once the
/// spec it follows ([`TargetSpec::follows`]) has chosen `slot`: one with the same controller,
/// one that shares a card type with it, one with at most its mana value or one that it blocked this
/// turn, and a different one where it says "another target".
fn pairs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    others: Bitboard<L::Slot>,
    slot: L::Slot,
) -> bool {
    let mut same = if spec.shares_card_type_with.is_some() {
        let types = counted(s.types(t, slot), spec.shares_among);
        others.filter(|other| s.types(t, other).intersects(types))
    } else if let Some((stat, _)) = spec.at_most_target {
        let most = s.filter_stat(t, slot, stat);
        others.filter(|other| s.filter_stat(t, other, stat) <= most)
    } else if spec.blocked_this_turn_by_target.is_some() {
        others & s.blocked_this_turn_by(s.object_ref(slot))
    } else if spec.owned_by_controller_of_target.is_some() {
        others.filter(|other| s.object(other).owner() == Some(s.controller(slot)))
    } else {
        others.filter(|other| s.controller(other) == s.controller(slot))
    };
    if spec.distinct {
        same.remove(slot);
    }
    !same.is_empty()
}

/// Whether every spec among `specs` that follows another ([`TargetSpec::follows`]) can be chosen
/// together with that one.
#[cold]
#[inline(never)]
pub(super) fn pairable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    specs: &[TargetSpec],
    candidates: impl Fn(&TargetSpec) -> TargetSet<L>,
) -> bool {
    specs.iter().all(|spec| {
        let of = spec.follows().filter(|_| spec.required() > 0);
        of.is_none_or(|of| {
            let others = candidates(spec).objects;
            let firsts = candidates(&specs[usize::from(of)]);
            !firsts
                .objects
                .filter(|slot| pairs(s, t, spec, others, slot))
                .is_empty()
                || !firsts
                    .players
                    .filter(|player| controls(s, others, player))
                    .is_empty()
        })
    })
}

/// Takes out of `set` what can't replace the target at `place`, for the spec at `ix`, because
/// a later target could not follow it (see CR 115.7a). While "that player controls" is chosen,
/// that is a player, or the controller of a permanent, with nothing for the later spec, one of
/// `candidates`, and while something "that shares a card type with it" is, a permanent with no
/// card type of that one, or while something "with equal or lesser mana value" is, a permanent
/// with less mana value than that one. While something "attached to" it is chosen, it is every permanent but the
/// current one and those with a legal permanent of the later spec attached.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn narrow_host<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ix: SpecIx,
    place: TargetPlace,
    decided: usize,
    candidates: impl Fn(&TargetSpec) -> TargetSet<L>,
    set: &mut TargetSet<L>,
) {
    let Some(Ok(specs)) = entry
        .ability_in(t)
        .map(vellum_card::Ability::targets_or_modes)
    else {
        return;
    };
    for (i, spec) in specs.iter().enumerate() {
        // What "that player controls" chose stays theirs, unless it is still to be changed,
        // when the new first permanent's controller need only have one to offer it.
        if spec.follows().map(usize::from) == Some(ix.index()) {
            // One that has left is illegal already, whoever the first target becomes (see
            // CR 115.7d), so it holds nobody back.
            let followers = || {
                placed(entry.targets.as_slice())
                    .filter(|(_, target)| target.spec().index() == i)
                    .filter_map(|(at, target)| {
                        let object = target.as_object().filter(|&o| s.is_current(o))?;
                        Some((at, object))
                    })
            };
            let chosen = followers().find(|(at, _)| at.index() < decided);
            if let Some((_, object)) = chosen {
                if spec.shares_card_type_with.is_some() {
                    let types: Types = s.types(t, object.slot);
                    set.objects = set
                        .objects
                        .filter(|slot| s.types(t, slot).intersects(types));
                } else if let Some((stat, _)) = spec.at_most_target {
                    let least = s.filter_stat(t, object.slot, stat);
                    set.objects = set
                        .objects
                        .filter(|slot| s.filter_stat(t, slot, stat) >= least);
                } else if spec.owned_by_controller_of_target.is_some() {
                    let owner = s.object(object.slot).owner();
                    set.objects = set.objects.filter(|slot| Some(s.controller(slot)) == owner);
                } else if spec.blocked_this_turn_by_target.is_some() {
                    set.objects = set.objects.filter(|slot| blocked(s, slot, object.slot));
                } else {
                    let theirs = s.controller(object.slot);
                    set.objects = set.objects.filter(|slot| s.controller(slot) == theirs);
                    set.players = set.players.filter(|player| player == theirs);
                }
            } else if followers().next().is_some() {
                // Each of several is still to be changed, so the new player needs one for each,
                // but for those that are illegal already, which may stay so (see CR 115.7d).
                let legal = followers().filter(|&(_, object)| {
                    (spec.controlled_by_target)
                        .is_none_or(|of| controlled_as_chosen(s, entry, of, object.slot))
                });
                let needed = u64::try_from(legal.count()).unwrap_or(u64::MAX).max(1);
                let others = candidates(spec).objects;
                set.objects = set.objects.filter(|slot| {
                    pairs(s, t, spec, others, slot)
                        && (needed == 1 || controls_all(s, others, s.controller(slot), needed))
                });
                set.players = set
                    .players
                    .filter(|player| controls_all(s, others, player, needed));
            }
        }
        // A new player must still be an opponent of the controller of each permanent chosen
        // as one "their opponents control" (see CR 115.7d).
        if spec.controlled_by_opponent_of_target.map(usize::from) == Some(ix.index()) {
            for (_, target) in placed(entry.targets.as_slice()) {
                let object = target.as_object().filter(|&o| s.is_current(o));
                if let Some(object) = object.filter(|_| target.spec().index() == i) {
                    let theirs = s.controller(object.slot);
                    set.players = set
                        .players
                        .filter(|player| s.opponents_of(player).contains(theirs));
                }
            }
        }
        if spec.attached_to_target.map(usize::from) != Some(ix.index())
            || !placed(entry.targets.as_slice()).any(|(_, target)| target.spec().index() == i)
        {
            continue;
        }
        let current = entry.targets.as_slice()[place.index()].as_object();
        let mut hosts = Bitboard::EMPTY;
        for slot in candidates(spec).objects.one_per_stack().sorted(|slot| slot) {
            if let Some(host) = s.object(slot).attached_to() {
                hosts.insert(host);
            }
        }
        set.objects = set
            .objects
            .filter(|slot| hosts.contains(slot) || current.is_some_and(|c| c.slot == slot));
    }
}

/// Whether the card `object` is owned by the player who is the target of the spec `owner`
/// ([`TargetSpec::owned_by_target`]) of `entry`, leaving aside the target at `except`.
pub(super) fn owned_by_chosen<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
    owner: u8,
    object: L::Slot,
) -> bool {
    placed(entry.targets.as_slice())
        .filter(|&(_, target)| target.spec().index() == usize::from(owner))
        .any(|(_, target)| {
            let controller = || target.as_object().map(|of| s.controller(of.slot));
            target.as_player().or_else(controller) == s.object(object).owner()
        })
}

/// Takes out of `set`, the options of the player spec at `ix`, the players whose graveyard
/// holds fewer cards than a later spec of "their graveyard" ([`TargetSpec::owned_by_target`])
/// requires with `x`, counting the cards among `candidates` of that spec: "The player announces
/// their choice of an appropriate object or player for each target the spell requires" (see
/// CR 601.2c).
#[cold]
#[inline(never)]
pub(super) fn narrow_graveyards<L: Layout>(
    s: &State<L>,
    specs: &[TargetSpec],
    ix: usize,
    x: u64,
    candidates: &dyn Fn(&TargetSpec) -> TargetSet<L>,
    set: &mut TargetSet<L>,
) {
    for spec in specs {
        if spec.owned_by_target.map(usize::from) != Some(ix) || spec.required_at(x) == 0 {
            continue;
        }
        let cards = candidates(spec).objects;
        set.players = set
            .players
            .filter(|player| owned_by(s, cards, Some(player)) >= spec.required_at(x));
    }
}

/// Whether, for every spec of "their graveyard" among `specs` that requires a card with `x`,
/// the spec of the player has a player left to choose ([`narrow_graveyards`]).
#[cold]
#[inline(never)]
pub(super) fn graveyards_hold<L: Layout>(
    s: &State<L>,
    specs: &[TargetSpec],
    x: u64,
    candidates: &dyn Fn(&TargetSpec) -> TargetSet<L>,
) -> bool {
    specs.iter().all(|spec| {
        let owner = spec.owned_by_target.filter(|_| spec.required_at(x) > 0);
        owner.is_none_or(|owner| {
            let mut players = candidates(&specs[usize::from(owner)]);
            narrow_graveyards(s, specs, owner.into(), x, candidates, &mut players);
            !players.players.is_empty()
        })
    })
}

/// Takes out of `set` the players who can't replace the target player at `ix` while cards of
/// "their graveyard" are chosen ([`TargetSpec::owned_by_target`]): one whose graveyard holds
/// fewer cards than are chosen could not take their places, as every target must stay legal
/// (see CR 115.7a).
#[cold]
#[inline(never)]
pub(super) fn narrow_owner<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ix: SpecIx,
    set: &mut TargetSet<L>,
) {
    let Some(Ok(specs)) = entry
        .ability_in(t)
        .map(vellum_card::Ability::targets_or_modes)
    else {
        return;
    };
    for (i, spec) in specs.iter().enumerate() {
        if spec.owned_by_target.map(usize::from) != Some(ix.index()) {
            continue;
        }
        let chosen = placed(entry.targets.as_slice())
            .filter(|&(_, target)| target.spec().index() == i)
            .count();
        for player in s.players_in_turn_order(set.players) {
            let held = s
                .unstacked(s.zone(ZoneKey::Of(player, Zone::Graveyard)))
                .count();
            if (held as usize) < chosen {
                set.players.remove(player);
            }
        }
    }
}

/// Takes out of `set` what can't join the targets `entry` already has for the spec at `ix`,
/// leaving aside the target at `except`, which is being replaced. A graveyard holds its
/// owner's cards, and "that opponent controls" leaves only permanents of an opponent who has no
/// target yet.
///
/// Targets are changed one at a time, in order (see CR 707.10c). Only those at places below
/// `decided` then bind a target to their graveyard: the later ones can still follow it to
/// another, so long as that graveyard holds a card for each of them.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn narrow<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    ix: SpecIx,
    except: Option<TargetPlace>,
    decided: usize,
    left: u8,
    set: &mut TargetSet<L>,
) {
    let others = || {
        placed(entry.targets.as_slice())
            .filter(|&(place, target)| Some(place) != except && target.spec() == ix)
    };
    let current = |target: Target<L>| target.as_object().filter(|&object| s.is_current(object));
    if spec.same_owner {
        // The first target comes from a graveyard that holds as many as were announced.
        if except.is_none() {
            if others().next().is_none() && left > 1 {
                holding(s, set, left.into(), PlayerSet::NOBODY);
            }
        } else if !others().any(|(place, _)| place.index() < decided) {
            let mut theirs = PlayerSet::NOBODY;
            for object in others().filter_map(|(_, target)| current(target)) {
                if let Some(owner) = s.object(object.slot).owner() {
                    theirs.insert(owner);
                }
            }
            let all = others().count() + 1;
            holding(s, set, u32::try_from(all).unwrap_or(u32::MAX), theirs);
        }
        for (place, target) in others() {
            if except.is_none() || place.index() < decided {
                let Some(object) = current(target) else {
                    continue;
                };
                let owner = s.object(object.slot).owner();
                set.objects = set.objects.filter(|slot| s.object(slot).owner() == owner);
            }
        }
    }
    if let Some(owner) = spec.owned_by_target.or(spec.owned_by_controller_of_target) {
        set.objects = set
            .objects
            .filter(|slot| owned_by_chosen(s, entry, owner, slot));
    }
    if let Some(of) = spec.attached_to_target {
        set.objects = set
            .objects
            .filter(|slot| attached_to_chosen(s, entry, of, slot));
    }
    if let Some(of) = spec.controlled_by_target {
        set.objects = set
            .objects
            .filter(|slot| controlled_as_chosen(s, entry, of, slot));
    }
    if let Some(of) = spec.controlled_by_opponent_of_target {
        set.objects = set
            .objects
            .filter(|slot| opposing_chosen(s, entry, of, slot));
    }
    if let Some(of) = spec.shares_card_type_with {
        set.objects = set
            .objects
            .filter(|slot| shares_type_with_chosen(s, t, entry, (of, spec.shares_among), slot));
    }
    if let Some(of) = spec.at_most_target {
        set.objects = set
            .objects
            .filter(|slot| at_most_chosen(s, t, entry, of, slot));
    }
    if let Some(of) = spec.blocked_this_turn_by_target {
        set.objects = set
            .objects
            .filter(|slot| blocked_by_chosen(s, entry, of, slot, false));
    }
    if spec.per != PerPlayer::No {
        // A changed target stays with its player, "that player" (see CR 608.2b).
        let own = except
            .and_then(|at| entry.targets.as_slice()[at.index()].chosen_for())
            .filter(|&of| {
                !spec.per.is_of_opponents()
                    || s.is_for(&Players::EachOpponent, of, entry.controller())
            });
        if let Some(own) = own {
            set.objects = set
                .objects
                .filter(|slot| s.controller_or_owner(slot) == Some(own));
        } else {
            // A first choice, or a copy whose controller is the player the target was chosen for.
            only_poisoned(s, spec, entry.controller(), set);
        }
        for (_, target) in others() {
            let theirs: Option<Seat> = target
                .chosen_for()
                .or_else(|| current(target).and_then(|object| s.controller_or_owner(object.slot)));
            if let Some(theirs) = theirs {
                set.objects = set
                    .objects
                    .filter(|slot| s.controller_or_owner(slot) != Some(theirs));
            }
        }
    }
}

/// How many targets `spec`, which requires a fixed number of them, takes with `x` announced for
/// `you` to choose: one for each player its "for each" names, where it says so
/// ([`TargetSpec::one_each`]). See CR 601.2c: "The player announces their choice of an
/// appropriate object or player for each target the spell requires."
pub(in crate::casting) fn fixed<L: Layout>(
    s: &State<L>,
    spec: &TargetSpec,
    you: Seat,
    x: u8,
) -> u8 {
    if !spec.one_each() {
        return spec.most(x, 0);
    }
    let players = match spec.per {
        // Players who share one graveyard have one between them.
        PerPlayer::Graveyard if s.shares_zones() => return 1,
        PerPlayer::Opponent | PerPlayer::PoisonedOpponents(_) => s.opponents_of(you),
        PerPlayer::All | PerPlayer::Graveyard | PerPlayer::No => s.players(),
    };
    u8::try_from(players.count()).unwrap_or(u8::MAX)
}

/// How many of the `fixed` targets of `spec` can be chosen from `set`, its options before any is
/// chosen. "For each opponent" requires one only of an opponent who has something legal
/// ([`TargetSpec::one_for_each_opponent`]), and "for each graveyard" only of a graveyard that has
/// ([`TargetSpec::one_per_graveyard`]); every other spec requires them all.
pub(in crate::casting) fn reachable<L: Layout>(
    s: &State<L>,
    spec: &TargetSpec,
    fixed: u8,
    set: impl FnOnce() -> TargetSet<L>,
) -> u8 {
    if !spec.one_each_that_has() {
        return fixed;
    }
    fixed.min(u8::try_from(most(s, spec, set())).unwrap_or(u8::MAX))
}

/// Leaves in `set` the cards of a graveyard that holds at least `count` of them, or whose
/// owner is one of `or`.
fn holding<L: Layout>(s: &State<L>, set: &mut TargetSet<L>, count: u32, or: PlayerSet) {
    let all = set.objects;
    set.objects = all.filter(|slot| {
        let owner = s.object(slot).owner();
        owner.is_some_and(|owner| or.contains(owner)) || owned_by(s, all, owner) >= u64::from(count)
    });
}

/// Whether the target at `at` of `entry` may still be kept as its new targets are chosen: not
/// once an earlier target of its spec has moved to another graveyard than its card is in, or
/// shares a creature type with it that the two must not share.
#[cold]
#[inline(never)]
pub(crate) fn may_keep<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    at: TargetPlace,
) -> bool {
    let owner = |target: Target<L>| {
        let object = target.as_object().filter(|&object| s.is_current(object))?;
        s.object(object.slot).owner()
    };
    let kept = entry.targets.as_slice()[at.index()];
    if spec.no_shared_type {
        return super::unshared::may_keep(s, t, entry, at);
    }
    // A card stays only while its owner is still the target player.
    if let Some(player) = spec.owned_by_target.or(spec.owned_by_controller_of_target) {
        return kept
            .as_object()
            .filter(|&object| s.is_current(object))
            .is_none_or(|object| owned_by_chosen(s, entry, player, object.slot));
    }
    // Equipment off the chosen creature must be changed, unless the creature has no other to
    // offer: the caller offers to keep a target that has no replacement.
    if let Some(of) = spec.attached_to_target {
        return kept
            .as_object()
            .filter(|&object| s.is_current(object))
            .is_none_or(|object| attached_to_chosen(s, entry, of, object.slot));
    }
    if let Some(of) = spec.controlled_by_target {
        return kept
            .as_object()
            .filter(|&object| s.is_current(object))
            .is_none_or(|object| controlled_as_chosen(s, entry, of, object.slot));
    }
    if let Some(of) = spec.controlled_by_opponent_of_target {
        return kept
            .as_object()
            .filter(|&object| s.is_current(object))
            .is_none_or(|object| opposing_chosen(s, entry, of, object.slot));
    }
    if let Some(of) = spec.shares_card_type_with {
        return kept
            .as_object()
            .filter(|&object| s.is_current(object))
            .is_none_or(|object| {
                shares_type_with_chosen(s, t, entry, (of, spec.shares_among), object.slot)
            });
    }
    if let Some(of) = spec.at_most_target {
        return kept
            .as_object()
            .filter(|&object| s.is_current(object))
            .is_none_or(|object| at_most_chosen(s, t, entry, of, object.slot));
    }
    if let Some(of) = spec.blocked_this_turn_by_target {
        return kept
            .as_object()
            .filter(|&object| s.is_current(object))
            .is_none_or(|object| blocked_by_chosen(s, entry, of, object.slot, true));
    }
    let Some(own) = owner(kept).filter(|_| spec.same_owner) else {
        return true;
    };
    placed(entry.targets.as_slice())
        .filter(|&(place, target)| place.index() < at.index() && target.spec() == kept.spec())
        .all(|(_, target)| owner(target).is_none_or(|earlier| earlier == own))
}

/// "For each opponent": the permanents of `objects` an opponent of `you` controls and the
/// cards in those players' graveyards, as checked again on resolution (see CR 608.2b).
/// The shared graveyard belongs to both players (see [`State::holds`]).
#[cold]
#[inline(never)]
pub(super) fn opponents<L: Layout>(
    s: &State<L>,
    objects: Bitboard<L::Slot>,
    you: Seat,
) -> Bitboard<L::Slot> {
    objects.filter(|slot| match s.controller_or_owner(slot) {
        Some(player) => s.is_for(&Players::EachOpponent, player, you),
        None => {
            s.object(slot).zone() == Zone::Graveyard
                && s.opponents_of(you)
                    .in_seat_order()
                    .any(|opponent| s.holds(opponent, slot))
        }
    })
}

/// Leaves in `set`, for "each opponent who has three or more poison counters as you cast this
/// spell", what belongs to an opponent of `you` with that many as the targets are chosen (see
/// CR 601.2c). A target already chosen remembers its player, who is all that is checked again on
/// resolution (see CR 608.2b) and as the target is changed.
#[cold]
#[inline(never)]
pub(super) fn only_poisoned<L: Layout>(
    s: &State<L>,
    spec: &TargetSpec,
    you: Seat,
    set: &mut TargetSet<L>,
) {
    let PerPlayer::PoisonedOpponents(least) = spec.per else {
        return;
    };
    let poisoned =
        |player: Seat| s.player_counters_of(player, CounterKind::Poison) >= L::Count::from(least);
    set.objects = set
        .objects
        .filter(|slot| match s.controller_or_owner(slot) {
            Some(player) => poisoned(player),
            None => s
                .opponents_of(you)
                .in_seat_order()
                .any(|opponent| poisoned(opponent) && s.holds(opponent, slot)),
        });
}

/// How many of `objects` `owner` owns.
fn owned_by<L: Layout>(s: &State<L>, objects: Bitboard<L::Slot>, owner: Option<Seat>) -> u64 {
    let theirs = objects.filter(|slot| s.object(slot).owner() == owner);
    s.each_token(theirs).count()
}

/// The most targets a restricted spec can choose from `set`: one for each opponent who
/// controls a candidate or has one in their graveyard, or for "from a single graveyard"
/// the most one graveyard holds.
#[cold]
#[inline(never)]
pub(in crate::casting) fn most<L: Layout>(
    s: &State<L>,
    spec: &TargetSpec,
    set: TargetSet<L>,
) -> u64 {
    if spec.owned_by_target.is_some()
        || spec.attached_to_target.is_some()
        || spec.controlled_by_opponent_of_target.is_some()
        || spec.follows().is_some()
    {
        // Each token of a stack is a target of its own.
        return s.each_token(set.objects).count();
    }
    if spec.same_owner {
        let most = (set.objects.one_per_stack().sorted(|slot| slot).into_iter())
            .map(|slot| owned_by(s, set.objects, s.object(slot).owner()))
            .max();
        return most.unwrap_or(0);
    }
    // A shared-deck game has one shared graveyard with no per-card owner: "for each opponent"
    // and "for each graveyard" take at most one card from it, and "for each player" takes at most
    // one per player.
    if spec.per != PerPlayer::No && s.shares_zones() {
        if spec.per != PerPlayer::All {
            return u64::from(!set.objects.is_empty());
        }
        if set
            .objects
            .one_per_stack()
            .sorted(|slot| slot)
            .into_iter()
            .any(|slot| s.controller_or_owner(slot).is_none())
        {
            return s
                .each_token(set.objects)
                .count()
                .min(u64::from(s.players().count()));
        }
    }
    let mut controllers = PlayerSet::NOBODY;
    for slot in set.objects.one_per_stack().sorted(|slot| slot) {
        if let Some(player) = s.controller_or_owner(slot) {
            controllers.insert(player);
        }
    }
    u64::from(controllers.count())
}
