//! Declaring and blocking attacking bands, and applying banding to combat damage.
//!
//! Implements: CR 702.22b, CR 702.22c, CR 702.22d, CR 702.22g, CR 702.22h, CR 702.22i, CR 702.22j, CR 702.22k

use super::shared_attack::{ask_attackers, attacking_player, payer_of};
use super::{attack_cost, declare_attacker, has};
use crate::bitboard::Bitboard;
use crate::card::{Ability, Keywords};
use crate::decision::{OPTIONS, Opt};
use crate::filter::{Evaluate, Filter};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{Memo, Pending, State};
use crate::table::GameTable;
use vellum_kernel::reference::Permanent;

/// Offers a new band for each creature that can start one, and each legal way to join a band
/// already declared. A band starts with a creature with banding, or with a creature with
/// "bands with other [quality]" that has the quality, and every legal band can be declared
/// in that order. An attacker is picked once. `can_join` checks any attack cost for the
/// target the creature would inherit from the existing band.
///
/// Under [CR 702.22c], "As a player declares attackers, they may declare that one or more attacking
/// creatures with banding and up to one attacking creature without banding (even if it has
/// “bands with other”) are all in a “band.” They may also declare that one or more attacking
/// [quality] creatures with “bands with other [quality]” and any number of other attacking
/// [quality] creatures are all in a band." Also, "each creature may be a member of only one of
/// them."
///
/// [CR 702.22c]: https://yawgatog.com/resources/magic-rules/#R70222c
#[cold]
#[inline(never)]
pub(super) fn append_attack_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
    list: &mut L::Queue<Opt<L>, OPTIONS>,
    mut can_join: impl FnMut(L::Slot, L::Slot) -> Result<bool, Full>,
) -> Result<(), Full> {
    let mut bands = Bitboard::EMPTY;
    for (_, band) in s.band_members() {
        bands.insert(band);
    }
    for slot in s
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| attackers.contains(slot))
    {
        if is_band(s, t, Bitboard::single(slot)) {
            list.push(Opt::Attack {
                slot,
                band: Some(slot),
            })?;
        }
        for first in s
            .battlefield()
            .iter()
            .copied()
            // A player's band is of creatures that they declare.
            .filter(|&first| bands.contains(first) && payer_of(s, first) == payer_of(s, slot))
        {
            let mut group = members(s, first);
            group.insert(slot);
            if is_band(s, t, group) && can_join(slot, first)? {
                list.push(Opt::Attack {
                    slot,
                    band: Some(first),
                })?;
            }
        }
    }
    Ok(())
}

/// Takes out of `list`, the creatures another player may choose to attack
/// ([`super::defenders::attack_chooser`]), what is the active player's to say: which attackers are in a
/// band (see [CR 702.22c]: "As a player declares attackers, they may declare that"). The active player says it of each creature once it is
/// chosen ([`append_bands_of_chosen`]). So that they are asked about every creature, a group is not
/// offered as one pick while the active player controls a creature that could form a band.
///
/// [CR 702.22c]: https://yawgatog.com/resources/magic-rules/#R70222c
#[cold]
#[inline(never)]
pub(super) fn leave_to_active_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    list: &mut L::Queue<Opt<L>, OPTIONS>,
) {
    let active = attacking_player(s);
    let one_by_one = (s.battlefield().iter()).any(|&slot| {
        s.controller(slot) == active
            && (has(s, slot, Keywords::BANDING) || bands_with(s, t, slot).next().is_some())
    });
    list.retain(|opt| {
        let in_band = matches!(opt, Opt::Attack { band: Some(_), .. });
        let group = matches!(opt, Opt::AttackAll(_));
        !in_band && (!group || !one_by_one)
    });
}

/// Appends to `list`, what the creature in `chosen` may attack, the bands the active player may put
/// it in when another player chose it: a new band, or one with a creature declared before it. That
/// creature need not be in a band yet, since the other player may have chosen it before the
/// creature with banding. A creature that joins a band attacks what the band does (see
/// [CR 702.22d]), so only a band that attacks one of the targets in `list` is offered, and those
/// already obey every restriction, requirement and cost.
///
/// [CR 702.22d]: https://yawgatog.com/resources/magic-rules/#R70222d
#[cold]
#[inline(never)]
pub(super) fn append_bands_of_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    chosen: L::Slot,
    list: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    // With nothing left to attack, the creature can't attack in a band either. One that has just
    // started a band is asked only what it attacks.
    if list.is_empty() || s.combat_band(chosen).is_some() {
        return Ok(());
    }
    let joined = |band| Opt::Attack {
        slot: chosen,
        band: Some(band),
    };
    let mut bands: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if is_band(s, t, Bitboard::single(chosen)) {
        bands.push(joined(chosen))?;
    }
    for &first in s.battlefield() {
        let Some(target) = s.object(first).attack_target() else {
            continue;
        };
        // A band is named by its first member.
        if first == chosen
            || payer_of(s, first) != payer_of(s, chosen)
            || s.combat_band(first).is_some_and(|band| band != first)
        {
            continue;
        }
        let mut group = members(s, first);
        group.insert(first);
        group.insert(chosen);
        if (list.iter()).any(|&opt| attack_cost::target_of(s, opt) == target)
            && is_band(s, t, group)
        {
            bands.push(joined(first))?;
        }
    }
    for &band in bands.iter() {
        list.push(band)?;
    }
    Ok(())
}

/// The declared members of the band whose first member is `first`.
fn members<L: Layout>(s: &State<L>, first: L::Slot) -> Bitboard<L::Slot> {
    s.band_members()
        .filter(|&(_, band)| band == first)
        .map(|(member, _)| member)
        .collect()
}

/// Whether `group` may be declared as one attacking band, under either of the two ways
/// [CR 702.22c] gives (see [`append_attack_options`]): creatures with banding and at most one
/// without, or creatures that all have a quality, one of which has "bands with other" that
/// quality. Each slot of `group` counts once: a stack of tokens in it is one that has yet to
/// attack, and a single token is split off it to join ([`attack`]).
///
/// [CR 702.22c]: https://yawgatog.com/resources/magic-rules/#R70222c
fn is_band<L: Layout>(s: &State<L>, t: &GameTable, group: Bitboard<L::Slot>) -> bool {
    let without_banding = group.filter(|slot| !has(s, slot, Keywords::BANDING));
    (without_banding != group && !without_banding.one_per_stack().several())
        || group.any(|member| {
            bands_with(s, t, member).any(|(ability, quality)| {
                let all = group.all(|other| has_quality(s, t, quality, member, other));
                if all {
                    // The ability formed a band, as it says.
                    crate::coverage::hit(ability);
                }
                all
            })
        })
}

/// The qualities of the "bands with other" abilities the permanent in `slot` has. One it has
/// lost, as to an effect that makes it lose all its abilities, is not among them.
///
/// Under [CR 702.22b], "If an effect causes a permanent to lose banding, the permanent loses all
/// “bands with other” abilities as well."
///
/// [CR 702.22b]: https://yawgatog.com/resources/magic-rules/#R70222b
fn bands_with<'s, L: Layout>(
    s: &'s State<L>,
    t: &'s GameTable,
    slot: L::Slot,
) -> impl Iterator<Item = (&'static Ability, &'static Filter)> + 's {
    s.abilities(t, slot)
        .filter_map(|(_, ability)| ability.bands_with().map(|quality| (ability, quality)))
}

/// Whether `other` has the quality of a "bands with other" ability of `holder`, read for its
/// controller through its text changes.
fn has_quality<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    quality: &Filter,
    holder: L::Slot,
    other: L::Slot,
) -> bool {
    quality.matches(s, t, other, s.controller(holder), &s.words_of(holder))
}

/// Joins the band and attacks its target. A new band's first member chooses its target. The creature
/// in `slot` becomes an attacker, unless it is one that another player chose and the active player
/// now puts in a band ([`append_bands_of_chosen`]).
///
/// Under [CR 702.22d], "All creatures in an attacking band must attack the same player, planeswalker,
/// or battle."
///
/// [CR 702.22d]: https://yawgatog.com/resources/magic-rules/#R70222d
#[cold]
#[inline(never)]
pub(super) fn attack<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    first: L::Slot,
) -> Result<(), Full> {
    let starting = slot == first;
    let chosen = matches!(
        *s.pending(),
        Pending::DeclareAttackers {
            attacker: Some(_),
            ..
        }
    );
    let slot = if chosen {
        slot
    } else {
        crate::zones::tokens::stack::split_one(s, sink, slot)?
    };
    let first = if starting { slot } else { first };
    let attacker = s.permanent_at(slot).expect("a declared attacker");
    s.remember(slot, Memo::CombatBand(first))?;
    if s.combat_band(first).is_none() {
        // It was declared on its own, and the two are now a band.
        s.remember(first, Memo::CombatBand(first))?;
    }
    if !chosen {
        declare_attacker(s, t, sink, attacker)?;
    }
    let aiming = if first == slot {
        Some(first)
    } else {
        let target = s
            .object(first)
            .attack_target()
            .expect("a band has an attack target");
        s.choose_attacked(attacker, target);
        None
    };
    ask_attackers(s, aiming);
    Ok(())
}

/// Applies the declared block to the other band members. Only the declared block must pass
/// the evasion checks. Members keep their own abilities and keep the band after losing banding.
///
/// See [CR 702.22e]: "Once an attacking band has been announced, it lasts for the rest of combat,
/// even if something later removes banding or 'bands with other' from one or more of the
/// creatures in the band."
/// Under [CR 702.22g], "Banding doesn't cause attacking creatures to share abilities, nor does it
/// remove any abilities."
/// Under [CR 702.22h], "If an attacking creature becomes blocked by a creature, each other creature in
/// the same band as the attacking creature becomes blocked by that same blocking creature."
///
/// [CR 702.22e]: https://yawgatog.com/resources/magic-rules/#R70222e
/// [CR 702.22g]: https://yawgatog.com/resources/magic-rules/#R70222g
/// [CR 702.22h]: https://yawgatog.com/resources/magic-rules/#R70222h
#[cold]
#[inline(never)]
pub(super) fn spread_block<L: Layout>(
    s: &mut State<L>,
    blocker: Permanent<L>,
    attacker: Permanent<L>,
) -> Result<(), Full> {
    let Some(band) = s.combat_band(attacker.slot()) else {
        return Ok(());
    };
    for index in 0..s.battlefield().len() {
        let member = s.battlefield()[index];
        if member != attacker.slot()
            && s.combat_band(member) == Some(band)
            && !s.object(blocker.slot()).blocks(member)
        {
            let member = s.permanent_at(member).expect("a band member");
            s.block(blocker, member)?;
        }
    }
    Ok(())
}

/// Under [CR 702.22i], "If one member of a band would become blocked due to an effect, the
/// entire band becomes blocked." These are `attackers` with the rest of each one's band.
///
/// [CR 702.22i]: https://yawgatog.com/resources/magic-rules/#R70222i
#[cold]
#[inline(never)]
pub(super) fn with_band_members<L: Layout>(
    s: &State<L>,
    attackers: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let mut all = attackers;
    for &attacker in s.battlefield() {
        let Some(band) = s
            .combat_band(attacker)
            .filter(|_| attackers.contains(attacker))
        else {
            continue;
        };
        for &member in s.battlefield() {
            if s.combat_band(member) == Some(band) {
                all.insert(member);
            }
        }
    }
    all
}

/// Applies every declared block to the other members of each blocked attacker's band, used
/// when [`crate::table::Capability::CombatRequirements`] defers band spreading until after
/// the declaration is finalized (see [CR 702.22h]).
///
/// [CR 702.22h]: https://yawgatog.com/resources/magic-rules/#R70222h
#[cold]
#[inline(never)]
pub(super) fn spread_blocks<L: Layout>(s: &mut State<L>) -> Result<(), Full> {
    for index in 0..s.battlefield().len() {
        let blocker_slot = s.battlefield()[index];
        let blocked = s.object(blocker_slot).blocked_attackers();
        if blocked.is_empty() {
            continue;
        }
        let perm = s.permanent_at(blocker_slot).expect("a declared blocker");
        for attacker in blocked.iter() {
            let attacker = s.permanent_at(attacker).expect("a declared attacker");
            spread_block(s, perm, attacker)?;
        }
    }
    Ok(())
}

/// A band still matters after its members lose banding, for example when two of its
/// blocked attackers together assign enough damage for trample.
#[cold]
#[inline(never)]
pub(super) fn affects_damage<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    s.band_members().next().is_some()
        || s.battlefield().iter().any(|&slot| {
            super::in_combat_now(s, slot)
                && (has(s, slot, Keywords::BANDING) || bands_with(s, t, slot).next().is_some())
        })
}

/// The player who assigns this creature's damage because the creatures it fights in combat
/// use banding: one of them has banding, or one has "bands with other [quality]" and the
/// quality, and another has the quality. A creature need not belong to an attacking band to
/// do this.
///
/// Under [CR 702.22j], "if an attacking creature is being blocked by a creature with banding, or by
/// both a [quality] creature with “bands with other [quality]” and another [quality] creature,
/// the defending player (rather than the active player) chooses how the attacking creature’s
/// damage is assigned."
/// Under [CR 702.22k], "if a blocking creature is blocking a creature with banding, or both a
/// [quality] creature with “bands with other [quality]” and another [quality] creature, the
/// active player (rather than the defending player) chooses how the blocking creature’s damage
/// is assigned."
///
/// [CR 702.22j]: https://yawgatog.com/resources/magic-rules/#R70222j
/// [CR 702.22k]: https://yawgatog.com/resources/magic-rules/#R70222k
#[cold]
#[inline(never)]
pub(super) fn assigner<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
) -> Option<crate::ids::Seat> {
    let recipients = super::assignment::recipients(s, source);
    let banders = recipients.filter(|slot| {
        has(s, slot, Keywords::BANDING)
            || bands_with(s, t, slot).any(|(ability, quality)| {
                // Another token of a stack is another creature with the quality.
                let shared = has_quality(s, t, quality, slot, slot)
                    && (s.multiplicity(slot) > 1
                        || recipients
                            .any(|other| other != slot && has_quality(s, t, quality, slot, other)));
                if shared {
                    // The ability moved the assignment of damage to the other player.
                    crate::coverage::hit(ability);
                }
                shared
            })
    });
    s.players_in_turn_order(s.defending_players())
        .find(|&seat| banders.any(|slot| s.controller(slot) == seat))
        .or_else(|| (!banders.is_empty()).then_some(s.turn().active()))
}
