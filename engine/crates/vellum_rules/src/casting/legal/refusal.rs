//! Why a player may not cast a card at priority now, which the client shows when the card is
//! clicked: the way of casting it that passes the most of the checks the priority options make.
//!
//! Implements: none. Reruns the checks of the casting rules (CR 601.3) to name the one a card fails.

use crate::card::{Castings, Face, FaceIx, ObjectAbility, Types};
use crate::continuous::rule_change;
use crate::decision::Refusal;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State, Zone};
use crate::table::{Capability, GameTable};

use super::super::costs::{From, foretold_sets};
use super::super::start;
use super::super::timing::instant_speed;
use super::activation::activatable;
use super::ways::{Ways, free_as_instant};
use super::{
    Bitboard, Situation, granted, library_top, preparation, refused_on_face, special, window,
};

impl<L: Layout, const TARGETS: bool> Situation<L, TARGETS> {
    /// See [CR 601.2a]: "To propose the casting of a spell, a player first moves that card
    /// ... from where it is to the stack." A permanent whose characteristics depend on a
    /// hand can gain or lose eligibility before the caster chooses modes and targets. Only
    /// those checks use this copy. The cast permission still sees the card in its hand.
    ///
    /// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
    #[inline]
    pub(super) fn for_targets(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        face: &Face,
        costs: Castings,
    ) -> Option<Box<State<L>>> {
        if !TARGETS || !s.layers_read_hands() || s.object(slot).zone() != Zone::Hand {
            return None;
        }
        let ability = face.spell_ability_with(costs)?;
        if ability.targets().is_empty() && ability.modes().is_none() {
            return None;
        }
        leaving_hand(s, t, slot)
            .inspect_err(|_| self.probe.mark_incomplete())
            .ok()
    }
}

/// `s` with the card in `slot` moved to the stack. Keep the copy out of the stack frame of the
/// ordinary cast check.
#[cold]
#[inline(never)]
pub(super) fn leaving_hand<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<Box<State<L>>, Full> {
    let mut after = Box::new(s.clone());
    let mut sink = crate::replacement::event::Sink::off();
    let (to, place) = (Zone::Stack, crate::zone::Place::Top);
    crate::zones::kept_counters::move_object(&mut after, t, &mut sink, slot, to, place)?;
    crate::continuous::layers::refresh(&mut after, t, &mut sink)?;
    Ok(after)
}

/// Keeps in `most` whichever of it and `r` got further through [`refused`]'s checks, which
/// run in the order of `progress`.
pub(super) fn keep_furthest<L: Layout>(most: &mut Option<Refusal<L>>, r: Refusal<L>) {
    let progress = |r| match r {
        Refusal::Timing { .. }
        | Refusal::LandPlayed
        | Refusal::Tapped
        | Refusal::SummoningSickness
        | Refusal::CantAttack { .. }
        | Refusal::CantBlock { .. }
        | Refusal::DefenderNeeds(_) => 0,
        Refusal::Mana => 1,
        Refusal::Cost => 2,
        Refusal::Target => 3,
    };
    if most.is_none_or(|m| progress(r) > progress(m)) {
        *most = Some(r);
    }
}

/// Why `player` may not cast the card in `slot` at priority now: the refusal of the way of
/// casting it, by face and casting options, that passes the most checks, or `land`, why they
/// may not play it as a land, if that passes as many. None if one way is legal, if they may
/// activate one of its abilities where it lies (cycling from a hand, or a mana ability from a
/// hand or a graveyard that priority offers), or if the card has no
/// face to cast and `land` is none.
pub(crate) fn refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    land: Option<Refusal<L>>,
) -> Result<Option<Refusal<L>>, Full> {
    if t.can(Capability::LendsLibraryTop)
        && let Some((unlent, _)) = library_top::unlent(s, player, Bitboard::single(slot))
    {
        return refusal(&unlent, t, player, slot, land);
    }
    let now = Situation::of(player);
    if activates_now(s, t, &now, slot)
        || crate::mana::offered_in_hand(s, t, player, slot)
        || crate::mana::offered_in_graveyard(s, t, player, slot)
    {
        return Ok(None);
    }
    cast(s, t, &now, slot, land, &mut false)
}

/// Whether `player` has a card they could cast now if they had the mana for it.
#[cold]
#[inline(never)]
pub(crate) fn lacks_only_mana<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    (s.unstacked(super::cast_sources(s, t, player))
        .sorted(|slot| slot)
        .into_iter())
    .any(|slot| matches!(refusal(s, t, player, slot, None), Ok(Some(Refusal::Mana))))
}

#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub(super) fn cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L>,
    slot: L::Slot,
    land: Option<Refusal<L>>,
    prohibited: &mut bool,
) -> Result<Option<Refusal<L>>, Full> {
    let player = now.player;
    let Some(def) = s.card_def(t, slot) else {
        return if s.prepare_spells_for(player).contains(slot) {
            preparation::refusal(s, t, now, slot, prohibited)
        } else {
            Ok(land)
        };
    };
    let zone = s.object(slot).zone();
    if zone == Zone::Exile
        && !def
            .face_ixs()
            .any(|face| start::permission(s, t, player, slot, face).is_some())
        && !super::super::exiled::offers(s, t, player, slot)
    {
        return Ok(Some(Refusal::Timing { by: None }));
    }
    let ways = Ways::of(s, t, player, slot, From::Priority);
    let in_own_hand = zone == Zone::Hand && s.object(slot).owner() == Some(player);
    let mut most = land;
    let check = |face, costs, from, increase, banned: &mut bool| {
        checked(s, t, now, slot, face, costs, from, increase, banned)
    };
    let meets_condition = |condition: &crate::card::Condition| {
        crate::interpret::holds_for(s, t, slot, player, condition)
    };
    for f in def.face_ixs() {
        let face = def.face(f);
        if !face.playable() && ways.printed_graveyard && face.casts_disturbed() {
            for costs in
                super::ways::disturbed(ways).graveyard_sets(face, t.keyed_grants(), &|_| false)
            {
                let Some(r) = check(f, costs, From::Priority, 0, prohibited) else {
                    return Ok(None);
                };
                keep_furthest(&mut most, r);
            }
        }
        if !face.playable() || face.types.intersects(Types::LAND) {
            continue;
        }
        let ways = ways.on_face(s, t, player, slot, f);
        let from = ways.from(From::Priority);
        for (costs, increase, plain) in
            ways.option_sets(face, t.keyed_grants(), in_own_hand, &meets_condition)
        {
            if plain && !ways.permitted(s, t, player, slot, face, costs) {
                keep_furthest(&mut most, Refusal::Timing { by: None });
                continue;
            }
            let Some(r) = check(f, costs, from, increase, prohibited) else {
                return Ok(None);
            };
            keep_furthest(&mut most, r);
        }
        if ways.foretold() {
            match foretold_refusal(s, t, now, slot, f, face, ways, from, prohibited) {
                None => return Ok(None),
                Some(r) => keep_furthest(&mut most, r),
            }
        }
        // Sneak's casts, in its caster's declare blockers step (see CR 702.190a).
        if window::open(s, t, player) {
            match window::refusal(s, t, now, slot, f, face, ways, in_own_hand, prohibited) {
                None => return Ok(None),
                Some(r) => keep_furthest(&mut most, r),
            }
        }
        if t.can(Capability::AlternativeCostRule)
            && ways.may_be_free()
            && super::costs_life(s, t, player, slot, f)
        {
            match super::library_top::life_refusal(s, t, now, slot, f, ways, prohibited) {
                None => return Ok(None),
                Some(r) => keep_furthest(&mut most, r),
            }
        }
        if t.can_either(Capability::AlternativeCostRule, Capability::KeyedCostRule)
            && granted::castable(
                s,
                t,
                now,
                slot,
                f,
                face,
                ways,
                from,
                in_own_hand,
                prohibited,
                &mut most,
            )?
        {
            return Ok(None);
        }
    }
    for (face, costs) in special::casts(s, t, player, slot, def, ways) {
        let from = ways.from(From::Priority);
        let Some(r) = check(face, costs, from, ways.increase, prohibited) else {
            return Ok(None);
        };
        keep_furthest(&mut most, r);
    }
    if most == Some(Refusal::Timing { by: None }) {
        most = Some(timing_refusal(s, t, player, slot, ways, def));
    }
    now.complete()?;
    Ok(most)
}

/// Names the source of a sorcery-speed restriction only when the card could
/// otherwise be cast at instant speed.
#[allow(
    clippy::disallowed_methods,
    reason = "checks each castable face for instant speed"
)]
fn timing_refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ways: Ways,
    def: &crate::card::CardDef,
) -> Refusal<L> {
    let instant = def.face_ixs().map(|f| def.face(f)).find(|face| {
        face.playable()
            && super::cast_condition_holds(s, t, player, slot, face)
            && (instant_speed(s, t, slot, face, player)
                || (ways.may_be_free()
                    && (free_as_instant(s, t, player, slot, face)
                        || granted::some_cost_as_instant(s, t, player, slot, face))))
    });
    let by = instant.and_then(|face| {
        rule_change::maker(s, t, RuleKind::CastOnlyAsSorcery, player, face)
            .and_then(|slot| s.permanent_at(slot))
    });
    Refusal::Timing { by }
}

/// Checks whether the proposed face may be cast with these casting options.
#[allow(clippy::too_many_arguments)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn checked<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face_index: FaceIx,
    costs: Castings,
    from: From,
    increase: u8,
    prohibited: &mut bool,
) -> Option<Refusal<L>> {
    let face = s.copiable(slot).turned(t, face_index).face(t);
    // The free cost and its flash permission must come from the same rule (see CR 118.9a).
    let timing_checked = from == From::PriorityFree
        && costs.is_free()
        && !face.types.intersects(Types::LAND)
        && free_as_instant(s, t, now.player, slot, face)
        && !rule_change::cast_only_as_sorcery(s, t, now.player, face);
    refused_apart(
        s,
        t,
        now,
        slot,
        face_index,
        face,
        costs,
        from,
        increase,
        timing_checked,
        prohibited,
    )
}

/// Whether the priority holder may activate one of the abilities of the object in `slot` now,
/// as [`activation_options`] would offer it: a card refused every way of being cast or played
/// may still be clicked for this. see CR 117.1b: "A player may activate an activated ability
/// any time they have priority."
fn activates_now<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L>,
    slot: L::Slot,
) -> bool {
    if t.can(Capability::GivesCardAbilities) && super::card_grants::activates(s, t, now, slot) {
        return true;
    }
    let facts = s.definition(slot).facts(t);
    if !facts.activates() {
        return false;
    }
    // Special actions, such as suspending a card, are not activated abilities (see CR 116.2), so a
    // ban on the source leaves them.
    let banned = super::activation::prohibited(s, t, now.player, slot);
    let special = |ability| {
        s.abilities(t, slot)
            .any(|(id, a)| id == ability && a.is_special_action())
    };
    let lost = !s.has_every_ability(slot);
    (facts.activated().map(ObjectAbility::Own)).any(|ability| {
        (!banned || special(ability))
            && (!lost || s.has(t, slot, ability))
            && activatable(s, t, now, slot, ability)
    })
}

/// The furthest refusal among the casts of a foretold card's `face` for its foretell cost
/// ([`foretold_sets`]), or `None` when one of them may be cast. Out of line: only a
/// foretold card comes here.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn foretold_refusal<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    f: FaceIx,
    face: &Face,
    ways: Ways,
    from: From,
    prohibited: &mut bool,
) -> Option<Refusal<L>> {
    let player = now.player;
    let mut most = Some(Refusal::Timing { by: None });
    let Some(status) = start::foretold(s, t, player, slot, f) else {
        return most;
    };
    for costs in foretold_sets(t, status, face, |condition| {
        crate::interpret::holds_for(s, t, slot, player, condition)
    }) {
        keep_furthest(
            &mut most,
            checked(s, t, now, slot, f, costs, from, ways.increase, prohibited)?,
        );
    }
    most
}

/// [`refused_on_face`] out of line, one copy for every caller but the priority decision's casts.
/// It is inlined with everything it calls, so each caller that names it compiles the whole check
/// again.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn refused_apart<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face_index: FaceIx,
    face: &'static Face,
    costs: Castings,
    from: From,
    increase: u8,
    timing_checked: bool,
    prohibited: &mut bool,
) -> Option<Refusal<L>> {
    refused_on_face(
        s,
        t,
        now,
        slot,
        face_index,
        face,
        costs,
        from,
        increase,
        timing_checked,
        prohibited,
    )
}
