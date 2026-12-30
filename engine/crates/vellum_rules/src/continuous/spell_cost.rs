//! Spell-cost rule changes (see [CR 601.2f]): per-decision cache and fallback scan.
//!
//! Implements: none. Computes spell-cost modifications from rule changes.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_card::{Amount, Castings, Face, Filter, Governed, ManaCost, Players, SpellCost, Zone};
use vellum_card::{Comparison, Stat, StatValue, Words};
use vellum_kernel::layout::{Layout, UnsignedNumber as _};
use vellum_kernel::rule_changes::{RuleId, RuleKind, Rules};
use vellum_kernel::trackers::Count;

use super::rule_change::{
    Spelled, accepts_through, any_maker_holds, in_a_scene, maker_of, merged_rules,
};
use crate::continuous::rule_change::played_from;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret;
use crate::state::State;
use crate::table::{Capability, GameTable};

mod casters;
mod changes;
mod command_zone;
mod counted;
mod emblems;
use counted::count_of;
use emblems::add_emblem_changes;
mod chosen;
mod nth;
mod own;
mod raises;
pub(super) mod started;
use casters::is_for_caster;
pub(crate) use changes::Less;
use changes::{CostChanges, chosen};
use chosen::{accepts_with_maker, reads_maker};
pub(crate) use nth::{count_matching_casts, is_the_first, would_be_the_nth};
use own::own_changes;
use raises::targeted;
pub(crate) use raises::{Raise, TargetPrices, lowers_per_target, targets_only_raise};

/// `cost`, the total cost of the spell `face` would be before the rule changes in force
/// ([`crate::cast`]'s `spell_cost`), as those that change what casting it costs `player` leave it,
/// as "Noncreature spells cost {1} more to cast." does. `spell` is the card being cast, "this" of
/// its own abilities, and `costs` the options it is or would be cast with, which "if it's
/// bargained" of one of them asks for. While the game's cards make no such change, one test and
/// `cost` as it was.
#[inline]
#[allow(clippy::too_many_arguments)]
pub fn spell_cost<L: Layout, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
    cost: ManaCost<u64, S>,
) -> Result<ManaCost<u64, S>, Full> {
    let of_kind = t.rules_of(RuleKind::SpellCost);
    if of_kind.is_empty() {
        Ok(cost)
    } else {
        Ok(cost_changes(s, t, of_kind, player, spell, face, costs, x)?.apply(cost))
    }
}

/// The least mana that `spell` can cost however much is taken off its cost, as "Each spell that would
/// cost less than three mana to cast costs three mana to cast." sets one: none without such a rule.
/// An increase is no minimum, since a reduction can take it away.
#[cold]
#[inline(never)]
pub(crate) fn least_spell_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
) -> Result<u64, Full> {
    let of_kind = t.rules_of(RuleKind::SpellCost);
    if of_kind.is_empty() {
        return Ok(0);
    }
    cost_changes(s, t, of_kind, player, spell, face, costs, x).map(|changes| changes.least())
}

/// [`spell_cost`] with `less` taken off as well, which the caster chose a reduction
/// for as they cast it: an emerge, harmonize or offering cost, or permanents sacrificed. It is one of
/// the cost reductions, so it also pays for cost increases and comes before a minimum (see
/// [CR 601.2f]): "The total cost is the mana cost or alternative cost (as determined in rule
/// 601.2b), plus all additional costs and cost increases, and minus all cost reductions."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn reduced_spell_cost<L: Layout, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
    mut cost: ManaCost<u64, S>,
    less: &Less,
) -> Result<ManaCost<u64, S>, Full> {
    let of_kind = t.rules_of(RuleKind::SpellCost);
    if !of_kind.is_empty() {
        let changes = cost_changes(s, t, of_kind, player, spell, face, costs, x)?;
        return Ok(changes.apply_with(cost, Some(less)));
    }
    if less.mana.is_some() {
        return Ok(CostChanges::default().apply_with(cost, Some(less)));
    }
    if cost.hybrid.has_monocolored() {
        Ok(crate::mana::reduced_cost(
            cost,
            cost.generic,
            less.generic,
            0,
        ))
    } else {
        cost.generic = cost.generic.saturating_sub(less.generic);
        Ok(cost)
    }
}

/// Active spell-cost rule changes for one player in one state, cached once per decision.
pub(crate) struct SpellCosts<L: Layout> {
    any: CostChanges,
    active: [Option<(RuleId, L::Slot)>; 8],
    len: u8,
    /// Those resolved effects make ([`started`]).
    started: Rules,
    overflow: bool,
}

mod granted;
use granted::granted_taxes;

impl<L: Layout> SpellCosts<L> {
    /// Scans the battlefield once for active [`RuleKind::SpellCost`] rules affecting `player`.
    #[cold]
    #[inline(never)]
    pub(crate) fn of(s: &State<L>, t: &GameTable, player: Seat) -> Self {
        let rules = t.rules_of(RuleKind::SpellCost);
        let (mut any, mut active, mut len) = (CostChanges::default(), [None; 8], 0usize);
        let started = s.started_rules_for(player).common(rules);
        if rules.is_empty() || first_spell_has_no_tax(s, t, player, rules) {
            return SpellCosts {
                any,
                active,
                len: 0,
                started,
                overflow: false,
            };
        }
        let overflow = |any, active| SpellCosts {
            any,
            active,
            len: 0,
            started,
            overflow: true,
        };
        if t.can(Capability::GrantsRule) {
            for tax in granted_taxes(s, t, player) {
                if len == active.len() {
                    return overflow(any, active);
                }
                active[len] = Some(tax);
                len += 1;
            }
        }
        let mut spells_cast = None;
        let (merges, lost) = (t.can(Capability::Merges), s.any_abilities_lost());
        for (slot, d) in s.permanents_with_derived() {
            let mut own = s.definition(slot).rules(t);
            if merges {
                own = own.union(merged_rules(s, t, slot));
            }
            for id in own.common(rules).iter() {
                let rule = t.rule(id);
                if !is_for_caster(s, slot, &rule.players, player, d.controller)
                    || !would_be_the_nth(s, t, id, player)
                    || !cost_rule_holds(s, t, slot, id, lost)
                {
                    continue;
                }
                let Governed::SpellCosts { spells, change, .. } = rule.what else {
                    unreachable!("a rule change about what a spell costs");
                };
                if spells == Filter::Any
                    && matches!(
                        change,
                        SpellCost::MoreBy(&Amount::Tally(
                            Players::You,
                            vellum_card::Tally::SpellsCast,
                            vellum_card::Span::ThisTurn,
                        ))
                    )
                {
                    // See CR 601.2f and see CR 601.2i: the new spell has yet to become cast.
                    any.more += *spells_cast.get_or_insert_with(|| {
                        u64::from(
                            s.counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, player)
                                .to_u32_saturating(),
                        )
                    });
                    continue;
                }
                if len == active.len() {
                    return overflow(any, active);
                }
                // Other dynamic amounts still need the permanent that makes the rule.
                if matches!(spells, Filter::Any) && counted::is_fixed(change) {
                    any.add(counted::this_turn(s, player, change), 0);
                } else {
                    active[len] = Some((id, slot));
                    len += 1;
                }
            }
        }
        if t.can_either(Capability::EmblemStatics, Capability::Eminence)
            && !command_zone::add_rules(s, t, player, rules, &mut any, &mut active, &mut len)
        {
            return overflow(any, active);
        }
        SpellCosts {
            any,
            active,
            len: u8::try_from(len).expect("at most 8 active spell-cost rules"),
            started,
            overflow: false,
        }
    }

    /// The last X where a mana-value filter can make the cost drop.
    pub(crate) fn last_x_cost_drop(
        &self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        face: &Face,
    ) -> Option<u64> {
        if face.cost.x == 0 {
            return None;
        }
        let drop_at = |rule: &vellum_card::RuleChange, words: &Words| {
            let Governed::SpellCosts { spells, change, .. } = rule.what else {
                return None;
            };
            last_drop_in_filter(spells, spells, face, change, words)
        };
        let external = if self.overflow {
            t.rules_of(RuleKind::SpellCost)
                .iter()
                .filter_map(|id| drop_at(t.rule(id), &Words::NONE))
                .max()
        } else {
            let made = (self.active[..usize::from(self.len)].iter().flatten())
                .filter_map(|&(id, slot)| drop_at(t.rule(id), &s.words_of(slot)));
            let started = (!self.started.is_empty())
                .then(|| s.started_rules_worded(player, self.started))
                .into_iter()
                .flatten();
            made.chain(started.filter_map(|(id, _, words)| drop_at(t.rule(id), &words)))
                .max()
        };
        let own = face
            .abilities
            .iter()
            .filter(|ability| ability.is_static_on_the_stack())
            .filter_map(|ability| ability.rule().and_then(|rule| drop_at(rule, &Words::NONE)))
            .max();
        external.max(own)
    }

    /// [`spell_cost`], with the rules this found for the player. `spell` is the card being cast.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn apply(
        &self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        spell: L::Slot,
        face: &Face,
        costs: Castings,
        x: u64,
        cost: ManaCost<u64>,
    ) -> Result<ManaCost<u64>, Full> {
        if self.overflow {
            let rules = t.rules_of(RuleKind::SpellCost);
            return Ok(cost_changes(s, t, rules, player, spell, face, costs, x)?.apply(cost));
        }
        let mut changes = self.any;
        let own = t.can(Capability::SelfCostReduction);
        if self.len == 0 && changes.is_none() && !own && self.started.is_empty() {
            return Ok(cost);
        }
        let spelled = Spelled::of(s, t, player, spell, face, costs);
        let spelled = spelled.as_ref();
        if !self.started.is_empty() {
            started::add(
                s,
                t,
                self.started,
                player,
                spell,
                face,
                spelled,
                x,
                &mut changes,
            );
        }
        if own {
            own_changes(s, t, player, spell, face, costs, spelled, x, &mut changes)?;
        }
        for (id, source) in self.active[..usize::from(self.len)].iter().flatten() {
            let Governed::SpellCosts { spells, change, .. } = t.rule(*id).what else {
                unreachable!("a rule change about what a spell costs");
            };
            // Only a card in the command zone changes costs and is cast itself.
            let applies = if *source == spell || !cast_from_its_zone(s, t, player, spell, spells) {
                false
            } else if reads_maker(t, spells) {
                accepts_with_maker(s, t, *source, spell, face, spells, spelled, x)
            } else if spells.reads_spell_targets() {
                let controller = s.derived(*source).controller;
                let targets = chosen(s, spell);
                let words = s.words_of(*source);
                let maker = (*source, controller, &words);
                targeted(s, t, spells, face, spelled, x, maker, targets)
            } else {
                accepts_through(spells, face, spelled, x, &s.words_of(*source))
            };
            if applies && changes::for_cast(change, t, face, costs) {
                let by = match change {
                    SpellCost::LessBy(_)
                    | SpellCost::LessByForKind(..)
                    | SpellCost::NextLessBy(_)
                    | SpellCost::NextAffinity(_)
                    | SpellCost::MoreBy(_)
                    | SpellCost::MoreOffTurn(_)
                    | SpellCost::LessManaForEach(_)
                    | SpellCost::LessPerSharedCardType(_)
                    | SpellCost::LessPerChosenColor
                    | SpellCost::LessPerSameNameInGraveyard { .. } => {
                        let controller = s.derived(*source).controller;
                        let spell = Some(spell);
                        count_of(
                            s, t, *source, controller, player, spell, face, spelled, change,
                        )?
                    }
                    SpellCost::LessPerTarget(_)
                    | SpellCost::LessPerCreatureTarget(_)
                    | SpellCost::MorePerTarget(_) => {
                        changes::counted_targets(s, chosen(s, spell), change)
                    }
                    SpellCost::More(_)
                    | SpellCost::Less(_)
                    | SpellCost::LessForKind(..)
                    | SpellCost::LessForBuyback(_)
                    | SpellCost::MoreForKind(..)
                    | SpellCost::AtLeast(_)
                    | SpellCost::LessMana(_)
                    | SpellCost::LessColoredMana(_)
                    | SpellCost::MoreColoredMana(_)
                    | SpellCost::PerExtraTarget(_)
                    | SpellCost::LessIfTargetController { .. }
                    | SpellCost::NextUndaunted
                    | SpellCost::Life(_) => 0,
                };
                changes.add(change, by);
            }
        }
        changes.settle_buyback(t, face, costs);
        Ok(changes.apply(cost))
    }
}

/// Whether a spell that `change` applied to if `before`, and applies to if `after`, now costs less.
const fn is_drop(change: SpellCost, before: bool, after: bool) -> bool {
    match change {
        SpellCost::Less(_)
        | SpellCost::LessForKind(..)
        | SpellCost::LessForBuyback(_)
        | SpellCost::LessBy(_)
        | SpellCost::LessByForKind(..)
        | SpellCost::NextLessBy(_)
        | SpellCost::NextUndaunted
        | SpellCost::NextAffinity(_)
        | SpellCost::LessMana(_)
        | SpellCost::LessColoredMana(_)
        | SpellCost::LessManaForEach(_)
        | SpellCost::LessPerTarget(_)
        | SpellCost::LessPerCreatureTarget(_)
        | SpellCost::LessIfTargetController { .. }
        | SpellCost::LessPerSameNameInGraveyard { .. }
        | SpellCost::LessPerChosenColor
        | SpellCost::LessPerSharedCardType(_) => !before && after,
        SpellCost::More(_)
        | SpellCost::MoreColoredMana(_)
        | SpellCost::MoreForKind(..)
        | SpellCost::MoreOffTurn(_)
        | SpellCost::MoreBy(_)
        | SpellCost::AtLeast(_)
        | SpellCost::PerExtraTarget(_)
        | SpellCost::Life(_)
        | SpellCost::MorePerTarget(_) => before && !after,
    }
}

/// A composed mana-value predicate can change only at one of its leaf thresholds.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
fn last_drop_in_filter(
    filter: Filter,
    whole: Filter,
    face: &Face,
    change: SpellCost,
    words: &Words,
) -> Option<u64> {
    match filter {
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp,
            value: StatValue::Number(n),
        } => {
            let least = face.cost.mana_value_with_x(0);
            // The mana values at which the comparison starts or stops holding.
            let n = u64::try_from(n).ok()?;
            let changes: &[u64] = match cmp {
                Comparison::AtLeast | Comparison::LessThan => &[n],
                Comparison::AtMost | Comparison::MoreThan => &[n + 1],
                Comparison::Equal => &[n, n + 1],
                Comparison::Prime => {
                    unreachable!("the card table refuses a cost change for a prime mana value")
                }
            };
            let drops = |x: &u64| {
                let accepted = |x| accepts_through(whole, face, None, x, words);
                is_drop(change, accepted(x - 1), accepted(*x))
            };
            (changes.iter())
                .filter_map(|value| value.checked_sub(least).filter(|&more| more > 0))
                .map(|more| more.div_ceil(u64::from(face.cost.x)))
                .filter(drops)
                .max()
        }
        Filter::Not(inner) => last_drop_in_filter(*inner, whole, face, change, words),
        Filter::All(filters) | Filter::AnyOf(filters) => filters
            .iter()
            .filter_map(|&inner| last_drop_in_filter(inner, whole, face, change, words))
            .max(),
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::Keywords(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::RepresentedByCard
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::ControllerHasAtMost(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::CommanderKeyword(_)
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::Targets { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::InZone(_)
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked => None,
    }
}

/// Whether `player` casts `spell` from a zone `spells` asks for ([`Filter::for_each_cast_zone`]),
/// as "Spells you cast from your graveyard" does; true of a filter that asks for none. A card
/// that is not on the stack yet would be cast from where it is, and a spell remembers its zone
/// ([`State::cast_from`]) in a game with a card that asks. "Your graveyard" is the caster's own, so
/// a spell cast from another player's is not one of these, but is one cast "from graveyards".
#[inline]
pub(crate) fn cast_from_its_zone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    spells: Filter,
) -> bool {
    !t.can(Capability::RemembersCastZone) || cast_from_zone(s, player, spell, spells)
}

#[cold]
#[inline(never)]
fn cast_from_zone<L: Layout>(s: &State<L>, player: Seat, spell: L::Slot, spells: Filter) -> bool {
    if !spells.asks_cast_zone() {
        return true;
    }
    let object = s.object(spell);
    let (from, own) = if object.zone() == Zone::Stack {
        let own = object.owner() == Some(player);
        // Another player's hand is not "your hand" ([`played_from`]).
        let from = s.cast_from(spell);
        let from = if from == Some(Zone::Hand) && !own {
            Some(Zone::Outside)
        } else {
            from
        };
        (from, own)
    } else {
        (Some(played_from(s, player, spell)), s.holds(player, spell))
    };
    let mut accepted = false;
    spells.for_each_cast_zone(&mut |zone, anyones| {
        accepted |= from == Some(zone) && (own || anyones || zone == Zone::Exile);
    });
    accepted
}

#[inline]
fn cost_rule_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    id: RuleId,
    lost: bool,
) -> bool {
    let holds = if t.rule_conditions_differ(id) {
        any_maker_holds(s, t, slot, id, None)
    } else if !lost {
        t.rule_condition(id).is_none_or(|c| {
            interpret::without_a_scene(s, slot, c)
                .unwrap_or_else(|| in_a_scene(s, t, slot, id, None))
        })
    } else if let Some((index, ability)) = maker_of(s, t, slot, id) {
        ability.condition().is_none_or(|c| {
            interpret::without_a_scene(s, slot, c)
                .unwrap_or_else(|| interpret::static_condition_holds(s, t, slot, index, ability))
        })
    } else {
        return false;
    };
    #[cfg(debug_assertions)]
    if holds && let Some((_, ability)) = maker_of(s, t, slot, id) {
        crate::coverage::hit(ability);
    }
    holds
}

/// A tax for earlier spells adds zero to the caster's first spell; no source of that tax
/// needs to be inspected when it is the only kind of spell cost rule in the table.
#[inline]
fn first_spell_has_no_tax<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: Rules,
) -> bool {
    rules == t.rules_of(RuleKind::SpellCountTax)
        && s.counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, player)
            .to_u32_saturating()
            == 0
}

/// [`spell_cost`] while the game's cards make a change of what a spell costs: each permanent whose
/// static ability makes one of `rules` for `player`, whose condition holds and whose filter accepts
/// the spell changes it. "Each opponent" and "you" are read for the permanent's controller (see [CR
/// 109.5]): "For a static ability, this is the current controller of the object it's on." Casting
/// applies these changes in order (see [CR 601.2f]): "The total cost is the mana cost or
/// alternative cost (as determined in rule 601.2b), plus all additional costs and cost increases,
/// and minus all cost reductions. If multiple cost reductions apply, the player may apply them in
/// any order. If the mana component of the total cost is reduced to nothing by cost reduction
/// effects, it is considered to be {0}. It can't be reduced to less than {0}." Then the greatest
/// floor: "Once the total cost is determined, any effects that directly affect the total cost are
/// applied." A reduction by generic mana leaves colored and hybrid symbols as they are (see [CR
/// 118.7a]): "Effects that reduce a cost by an amount of generic mana affect only the generic mana
/// component of that cost. They can't affect the colored or colorless mana components of that
/// cost."
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn cost_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
) -> Result<CostChanges, Full> {
    let mut changes = CostChanges::default();
    let spelled = Spelled::of(s, t, player, spell, face, costs);
    let spelled = spelled.as_ref();
    if t.can(Capability::SelfCostReduction) {
        own_changes(s, t, player, spell, face, costs, spelled, x, &mut changes)?;
    }
    let started = s.started_rules_for(player).common(rules);
    if !started.is_empty() {
        started::add(s, t, started, player, spell, face, spelled, x, &mut changes);
    }
    if first_spell_has_no_tax(s, t, player, rules) {
        changes.settle_buyback(t, face, costs);
        return Ok(changes);
    }
    // Whether the rule may change this cost, its words read through `words`. What asks its maker or
    // the targets is read of each maker below.
    let fits = |id, words: &Words| {
        let Governed::SpellCosts { spells, change, .. } = t.rule(id).what else {
            unreachable!("a rule change about what a spell costs");
        };
        changes::for_cast(change, t, face, costs)
            && (reads_maker(t, spells)
                || spells.reads_spell_targets()
                || accepts_through(spells, face, spelled, x, words)
                    && cast_from_its_zone(s, t, player, spell, spells))
    };
    let printed =
        (rules.iter().filter(|&id| fits(id, &Words::NONE))).fold(Rules::NONE, Rules::with);
    // Two permanents that make one rule may say it with other words once a text change is in force.
    let worded = s.changes_text();
    let matching = if worded { rules } else { printed };
    if matching.is_empty() {
        changes.settle_buyback(t, face, costs);
        return Ok(changes);
    }
    if t.can(Capability::GrantsRule) {
        granted::apply(s, t, player, spell, face, costs, spelled, x, &mut changes);
    }
    let merges = t.can(Capability::Merges);
    let lost = s.any_abilities_lost();
    for (slot, d) in s.permanents_with_derived() {
        let mut own = s.definition(slot).rules(t);
        if merges {
            own = own.union(merged_rules(s, t, slot));
        }
        for id in own.common(matching).iter() {
            let rule = t.rule(id);
            let Governed::SpellCosts { spells, change, .. } = rule.what else {
                unreachable!("a rule change about what a spell costs");
            };
            if is_for_caster(s, slot, &rule.players, player, d.controller)
                && would_be_the_nth(s, t, id, player)
                && (!worded || fits(id, &s.words_of(slot)))
                && (!reads_maker(t, spells)
                    || accepts_with_maker(s, t, slot, spell, face, spells, spelled, x))
                && (!spells.reads_spell_targets() || {
                    let targets = chosen(s, spell);
                    let maker = (slot, d.controller, &s.words_of(slot));
                    targeted(s, t, spells, face, spelled, x, maker, targets)
                })
                && cost_rule_holds(s, t, slot, id, lost)
            {
                let by = if change.counts_targets() {
                    changes::counted_targets(s, chosen(s, spell), change)
                } else {
                    count_of(
                        s,
                        t,
                        slot,
                        d.controller,
                        player,
                        Some(spell),
                        face,
                        spelled,
                        change,
                    )?
                };
                changes.add(change, by);
            }
        }
    }
    if t.can(Capability::Eminence) && s.has_command_zone_cards() {
        command_zone::add_changes(s, t, player, spell, printed, &mut changes);
    }
    if t.can(Capability::EmblemStatics) {
        add_emblem_changes(s, t, player, printed, &mut changes);
    }
    changes.settle_buyback(t, face, costs);
    Ok(changes)
}
