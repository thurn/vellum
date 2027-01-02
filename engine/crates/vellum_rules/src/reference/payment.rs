//! Selects the payment reference and reads mana sources for the unit matcher.
//!
//! Implements: none. Checks payability independently of the optimized solver.

use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, CostAction, CostPart, ManaCost};
use crate::continuous::ability_cost::is_raised;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana::Paying;
use crate::state::State;
use crate::table::{Capability, GameTable, is_hand_mana};

use super::{Units, controls, reference_pays, sequences, spendable};

/// A sequence can pay the prices of mana abilities, combine the terms of changed mana,
/// or tap a permanent and then sacrifice it for mana.
pub(super) fn uses_sequences(t: &GameTable) -> bool {
    t.can_either(Capability::PricedMana, Capability::ManaChanges)
        || t.can(Capability::SacrificeAlternative)
}

/// Checks payment without outlets. Excluded permanents cannot make mana. The units
/// in `spare` come from convoke or improvise and can pay the final cost. Returns
/// `None` if the selected reference cannot represent the payment.
pub(super) fn reference_payment<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    paying: Paying<L>,
    exclude: Bitboard<L::Slot>,
    spare: &[u8],
) -> Option<bool> {
    if uses_sequences(t) {
        return sequences::reference_sequences_with(s, t, player, cost, paying, exclude, spare);
    }
    let mut units = reference_units(s, t, player, paying, exclude)?;
    for &kinds in spare {
        units.push(kinds).ok()?;
    }
    Some(reference_pays(units.as_slice(), cost))
}

/// Reads the unrestricted units once for the probes that try several costs against
/// the same pool and sources. Returns `None` if the unit reader cannot represent them.
pub(super) fn unrestricted_units<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Option<Units> {
    reference_units(s, t, player, Paying::NOTHING, Bitboard::EMPTY)
}

/// [`unrestricted_units`] of the permanents that aren't in `exclude`.
pub(super) fn units_without<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    exclude: Bitboard<L::Slot>,
) -> Option<Units> {
    reference_units(s, t, player, Paying::NOTHING, exclude)
}

/// The units of mana `player` could spend now on what `paying` is for, each as the set of
/// kinds it may be: their floating mana, and one activation per permanent they control
/// with a mana ability whose only costs are {T}, sacrificing it, or both, read from its face
/// up, excluding the permanents in `exclude`. Restricted mana counts only if its restriction
/// accepts the spell being paid for (see [CR 106.6]). Returns `None` where a
/// permanent's mana abilities make different amounts, which units cannot say, or where there
/// are more than [`UNITS`](super::UNITS).
///
/// See [CR 605.1a](https://yawgatog.com/resources/magic-rules/#R6051a): "An activated ability is
/// a mana ability if it meets all of the following criteria: it doesn't require a target ...,
/// it could add mana to a player's mana pool when it resolves, it's not a loyalty ability ...,
/// and its cost and effect don't move any card to or from a library."
/// See [CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026): "A creature's activated
/// ability with the tap symbol or the untap symbol in its activation cost can't be activated
/// unless the creature has been under its controller's control continuously since their most
/// recent turn began."
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
fn reference_units<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
    exclude: Bitboard<L::Slot>,
) -> Option<Units> {
    if super::limits_generic(t) {
        return None;
    }
    let mut units = Units::new();
    for (k, &n) in s.player(player).mana().amounts().iter().enumerate() {
        for _ in 0..vellum_kernel::UnsignedNumber::to_u64(n) {
            units.push(1u8 << k).ok()?;
        }
    }
    for mana in s.player(player).remembered_mana() {
        if paying.reads_restrictions(t) && paying.accepts_held(s, t, mana) {
            units
                .push(crate::card::ManaSet::one(mana.color).colors)
                .ok()?;
        }
    }
    for &slot in s.battlefield() {
        let d = s.derived(slot);
        let o = s.object(slot);
        if d.controller != player || exclude.contains(slot) || mana_locked(s, t, player, slot) {
            continue;
        }
        if crate::continuous::rule_change::cant_be_sacrificed(s, t, slot) {
            return None;
        }
        // It reads no life that a mana ability takes.
        if super::sequences::life::life_added(s, t, slot) != 0 {
            return None;
        }
        let can_tap = !(o.is_tapped() || tap_barred(s, t, slot));
        // The intrinsic mana abilities of its basic land types make one mana each (see CR 305.6).
        let mut kinds = if can_tap {
            s.intrinsic_mana(t, slot)
        } else {
            0
        };
        let mut amount = (kinds != 0).then_some(1);
        // A permanent that lost the ability has none to tap (see CR 613.1f).
        for (ability, a) in s.abilities(t, slot) {
            if a.cost().does(CostAction::Sacrifice)
                && crate::continuous::rule_change::cant_sacrifice_to_pay(s, t, player, slot)
            {
                continue;
            }
            let parts = a.cost().parts();
            let payable = a.cost().mana.is_zero()
                && !parts.is_empty()
                && (can_tap || !a.cost().does(CostAction::Tap))
                // A card's exile from a hand is no payment of a permanent.
                && (!a.cost().does(CostAction::Exile) || a.exiles_permanent())
                && parts.iter().all(|part| {
                    matches!(
                        part,
                        CostPart::This(
                            CostAction::Tap | CostAction::Sacrifice | CostAction::Exile
                        )
                    )
                });
            // Restricted mana pays only for what its restriction accepts (see CR 106.6).
            if a.kind() != AbilityKind::Mana
                || a.is_effect_mana()
                || !payable
                || a.timing().needs_priority()
                || !spendable(s, t, paying, slot, (ability, a))
                || !controls(s, t, player, slot, a, &s.ability_words(t, slot, ability))
            {
                continue;
            }
            if let Some(n) = amount.filter(|&n| n != a.produces().amount) {
                // Mana abilities that make different amounts of the same kinds, as "{T}: Add
                // {U}." and "{T}, Sacrifice this land: Add {U}{U}.": the most one of them
                // makes, as its controller chooses which to activate (see CR 605.3a).
                if kinds != a.produces().colors {
                    return None;
                }
                amount = Some(n.max(a.produces().amount));
                continue;
            }
            amount = Some(a.produces().amount);
            kinds |= a.produces().colors;
        }
        if let Some(n) = amount.filter(|_| kinds != 0) {
            // A stack of identical tokens is one permanent that stands for several, each with
            // the ability (see CR 111.4 on tokens, and see CR 605.3a on activating each one). A stack
            // too big for the units makes the push fail, which gives up as for any other excess.
            let copies = s.multiplicity(slot).min(super::UNITS as u64 + 1);
            for _ in 0..u64::from(n) * copies {
                units.push(kinds).ok()?;
            }
        }
    }
    if t.can(Capability::HandMana) {
        // A card in their hand whose mana ability exiles it makes its mana once, as the
        // payment may activate it (see CR 605.3a): "A player may activate an activated mana
        // ability whenever they have priority, whenever they are casting a spell or
        // activating an ability that requires a mana payment, or whenever a rule or effect
        // asks for a mana payment".
        for &slot in s.hand_by_definition(player).as_slice() {
            let Some((_, a)) = s
                .abilities(t, slot)
                .find(|&(_, a)| is_hand_mana(a) && !is_raised(s, t, player, slot, a))
                .filter(|_| !mana_locked(s, t, player, slot))
            else {
                continue;
            };
            for _ in 0..a.produces().amount {
                units.push(a.produces().colors).ok()?;
            }
        }
    }
    Some(units)
}

/// Whether a static ability of a permanent on the battlefield keeps `player` from activating
/// the mana abilities of the object in `slot`, as "Activated abilities of artifacts can't
/// be activated." does those of an artifact (see CR 602.5), and "Activated abilities of sources
/// with the chosen name can't be activated." those of a card in a hand or a graveyard too. Read from each permanent's
/// abilities and filter, sharing no code with the rules' `rule_change::mana_locked`, which reads
/// the rule changes in force from the layers. Or a resolved effect does, on that permanent alone, as
/// "Its activated abilities can't be activated for as long as it remains tapped." says, or for the
/// player and every source, as "that player can't ... activate abilities" says: read from the list
/// of effects.
pub(super) fn mana_locked<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    use crate::filter::Evaluate;
    use crate::state::{Affects, Payload};
    use vellum_card::{AbilitySources, Governed, Named, RuleChange, When};
    let here = s.object_ref(slot);
    // "Only during their own turns" stops nothing on the player's own turn (see CR 102.1).
    let stops_now =
        |when| when == When::Never || when == When::OnlyOnOwnTurn && s.turn().active() != player;
    if s.effects().iter().any(|e| {
        let Payload::Rule(rule) = e.payload else {
            return false;
        };
        let what = t.rule(rule).what;
        matches!(what, Governed::ActivateAbilitiesOf(_)) && e.affected.as_object() == Some(here)
            || matches!(
                what,
                Governed::ActivateAbilities {
                    sources: AbilitySources::Any,
                    mana_abilities: true,
                }
            ) && stops_now(t.rule(rule).when)
                && e.affected == Affects::Player(player)
    }) {
        return true;
    }
    s.battlefield().iter().any(|&maker| {
        // A player may have paid to ignore it (see CR 116.2d).
        if crate::game::ignoring::ignores(s, t, maker, player) {
            return false;
        }
        let controller = s.controller(maker);
        s.abilities(t, maker).any(|(ability, a)| {
            // One that says when it applies, as "During your turn, your opponents can't ..." does,
            // locks nothing at any other time (see CR 604.2).
            let applies = || {
                a.condition().is_none_or(|condition| {
                    let words = s.ability_words(t, maker, ability);
                    crate::interpret::holds_for_source(s, t, maker, condition, words)
                })
            };
            a.kind() == AbilityKind::Static
                && matches!(
                    a.rule(),
                    Some(&RuleChange {
                        players,
                        what: Governed::ActivateAbilities {
                            sources,
                            mana_abilities: true,
                        },
                        when,
                    }) if stops_now(when)
                        && s.is_for(&players, player, controller)
                        && match sources {
                            AbilitySources::Matching(sources) => {
                                s.object(slot).on_battlefield()
                                    && sources.matches(s, t, slot, controller, &s.words_of(maker))
                            }
                            AbilitySources::ChosenPermanent => s.chosen_as_entered(maker).contains(slot),
                            AbilitySources::AttachedTo => {
                                s.object(maker).attached_to() == Some(slot)
                            }
                            AbilitySources::InZone(zone) => s.object(slot).zone() == zone,
                            AbilitySources::Named(Named::Chosen) => {
                                s.has_chosen_name(t, maker, slot)
                            }
                            AbilitySources::Named(_)
                            | AbilitySources::Others(_)
                            | AbilitySources::GraveyardMatching(_)
                            // A power-up ability with mana is asked of as it is offered.
                            | AbilitySources::PowerUp => false,
                            AbilitySources::Any => true,
                        }
                )
                && applies()
        })
    })
}

/// Whether no ability of the permanent in `slot` with {T} in its cost can be activated: it came
/// under its controller's control too recently, or a rule change forbids such abilities.
pub(super) fn tap_barred<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    use crate::continuous::rule_change::{tap_abilities_banned, too_new_to_tap};
    too_new_to_tap(s, t, slot, s.derived(slot)) || tap_abilities_banned(s, t, slot)
}
