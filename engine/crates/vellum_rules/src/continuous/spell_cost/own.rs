//! What a spell's own static abilities change of its cost, as "This spell costs {2} less to cast
//! if it's bargained." does.
//!
//! Implements: none. Adds up the changes of the rules `spell_cost` names.

use vellum_card::{Ability, Castings, Condition, Face, Filter, Governed, SpellCost, Zone};
use vellum_kernel::layout::Layout;

use super::changes::CostChanges;
use super::raises::controller_satisfies;
use super::{cast_from_its_zone, chosen, count_of, targeted, would_be_the_nth};
use crate::casting;
use crate::continuous::rule_change::{Spelled, accepts_through};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Whether the condition of `ability`, a static ability of `spell` that changes its cost, holds
/// for a cast of `face` with the options `costs`. "If it's bargained" is read of the options:
/// the caster announces them (see [CR 601.2b]) before the total cost is found (see
/// [CR 601.2f]), and pays them after it, so the game remembers no payment yet. For bargain,
/// the rule says so (see [CR 702.166b]): "If a spell’s controller declares the intention to pay
/// that spell’s bargain cost, that spell has been “bargained.”"
///
/// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
/// [CR 702.166b]: https://yawgatog.com/resources/magic-rules/#R702166b
pub(super) fn condition_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: L::Slot,
    player: Seat,
    face: &Face,
    costs: Castings,
    ability: &Ability,
) -> bool {
    let paid = |kind| costs.kinds(face, t.keyed_grants()).contains(kind);
    match ability.condition() {
        Some(&Condition::Paid(kind)) => paid(kind),
        Some(&Condition::Not(&Condition::Paid(kind))) => !paid(kind),
        _ => ability.condition().is_none_or(|condition| {
            interpret::for_cast(s, t, spell, player, Some(spell), |scene| {
                scene.holds(condition)
            })
        }),
    }
}

/// Adds the changes the spell's own static abilities make to what it costs, as affinity does
/// (see [CR 702.41a]): "Affinity is a static ability that functions while the spell with
/// affinity is on the stack." The spell is on the stack as its cost is determined (see
/// [CR 601.2a]): "a player first moves that card (or that copy of a card) from where it is to
/// the stack." A check of whether it could be cast reads them of the card where it is, as it
/// would be read there. They count as the cost is determined and are locked in with it (see
/// [CR 601.2f]): "Then the resulting total cost becomes “locked in.” If effects would change
/// the total cost after this time, they have no effect." `costs` are the options the spell is
/// or would be cast with, none for a card whose cost is only shown.
///
/// [CR 702.41a]: https://yawgatog.com/resources/magic-rules/#R70241a
/// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn own_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    spelled: Option<&Spelled>,
    x: u64,
    changes: &mut CostChanges,
) -> Result<(), Full> {
    // What the permission it is cast under from exile takes off.
    if t.can(Capability::CastsExiled) {
        changes.less += u64::from(casting::exiled_discount(s, t, player, spell, face));
    }
    // The spell's own text, as the spell the card would be while it is not on the stack yet.
    let words = s.words_as_spell(spell);
    let this = (spell, player, &words);
    for ability in face.abilities {
        let Some(rule) = ability.rule() else {
            continue;
        };
        let Governed::SpellCosts { spells, change, .. } = rule.what else {
            continue;
        };
        // Only a static ability that functions on the stack changes its own spell's cost. A
        // permanent's rule about other spells may have a filter that means nothing here, as
        // "Spells with the chosen name cost {3} more to cast." has before a name is chosen
        // (see CR 113.6: "Abilities of all other objects usually function only while that
        // object is on the battlefield.").
        if !ability.is_static_on_the_stack() || !super::changes::for_cast(change, t, face, costs) {
            continue;
        }
        // "If it targets a creature with flying" asks for the targets chosen so far, none
        // before the spell is cast ([`super::TargetPrices`] finds what choosing some would
        // change).
        let applies = if spells.reads_spell_targets() {
            targeted(s, t, spells, face, spelled, x, this, chosen(s, spell))
                && change
                    .target_controller_condition()
                    .is_none_or(|condition| {
                        let targets = chosen(s, spell);
                        controller_satisfies(s, t, this, targets, spells, condition)
                    })
        } else {
            accepts_through(spells, face, spelled, x, &words)
        };
        let applies = applies && cast_from_its_zone(s, t, player, spell, spells);
        if !s.is_for(&rule.players, player, player)
            || !applies
            || !t
                .rule_id(rule)
                .is_none_or(|id| would_be_the_nth(s, t, id, player))
            || !condition_holds(s, t, spell, player, face, costs, ability)
        {
            continue;
        }
        #[cfg(debug_assertions)]
        crate::coverage::hit(ability);
        let by = count_of(
            s,
            t,
            spell,
            player,
            player,
            Some(spell),
            face,
            spelled,
            change,
        )?;
        changes.add(change, by);
    }
    if let Some((spells, change)) = by_permission(s, t, spell, player, face, false) {
        let targets = chosen(s, spell);
        if targeted(s, t, spells, face, spelled, x, this, targets) {
            changes.add(change, 0);
        }
    }
    // The affinity its permission gives it, beside its own (see [CR 702.41b]): "If a spell has
    // multiple instances of affinity, each of them applies."
    //
    // [CR 702.41b]: https://yawgatog.com/resources/magic-rules/#R70241b
    if let Some(change) = permitted_affinity(s, t, spell, player, face) {
        let spell_card = Some(spell);
        let by = count_of(
            s, t, spell, player, player, spell_card, face, spelled, change,
        )?;
        changes.add(change, by);
    }
    Ok(())
}

/// The reduction of the affinity that the permission `player` casts `face` of `spell` under gives
/// it, as "If you do, it has affinity for artifacts." says
/// ([`vellum_card::CastTerms::with_affinity`]). A spell on the stack remembers the card that gave
/// the permission, and a card not cast yet has the permission itself.
#[inline]
fn permitted_affinity<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: L::Slot,
    player: Seat,
    face: &Face,
) -> Option<SpellCost> {
    let source = if s.object(spell).zone() == Zone::Stack {
        s.affinity_given_by(s.object_ref(spell))?
    } else {
        casting::affinity_by_permission(s, t, player, spell, face)?
    };
    let Governed::SpellCosts { change, .. } = t.def(source).permit_affinity()?.what else {
        unreachable!("affinity is a change to what a spell costs");
    };
    Some(change)
}

/// What takes off the increase in cost of the permission that `player` casts `face` of `spell`
/// under, and the spells it does so for, as "If that spell doesn't target a creature you control, it
/// costs {8} more to cast this way." says ([`vellum_card::CastTerms::costs_more_unless`]). A spell
/// on the stack remembers the card that gave the permission by its increase. A card not cast yet has
/// the permission itself, read only where the cast is `increased` by one: with no target chosen,
/// nothing is taken off, so only the prices of its possible targets ask that
/// ([`super::TargetPrices`]).
#[inline]
pub(super) fn by_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: L::Slot,
    player: Seat,
    face: &Face,
    increased: bool,
) -> Option<(Filter, SpellCost)> {
    let source = if s.object(spell).zone() == Zone::Stack {
        s.cost_increased_by(s.object_ref(spell))?
    } else if increased {
        casting::increased_by_permission(s, t, player, spell, face)?
    } else {
        return None;
    };
    let Governed::SpellCosts { spells, change, .. } =
        t.def(source).permit_costs_more_unless()?.what
    else {
        unreachable!("the terms hold a change to what spells cost");
    };
    Some((spells, change))
}
