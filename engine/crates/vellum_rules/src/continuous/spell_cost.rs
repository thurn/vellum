//! Spell-cost rule changes (see [CR 601.2f]): per-decision cache and fallback scan.
//!
//! Implements: none. Computes spell-cost modifications from rule changes.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use crate::state::Target;
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_card::{Amount, Castings, Face, Filter, Governed, ManaCost, Players, SpellCost, Zone};
use vellum_card::{Comparison, Stat, StatValue, Types};
use vellum_kernel::layout::UnsignedNumber as _;
use vellum_kernel::layout::{Layout, Queue};
use vellum_kernel::rule_changes::{RuleId, RuleKind, Rules};
use vellum_kernel::trackers::Count;

use super::rule_change::{
    Spelled, accepts, accepts_spelled, any_maker_holds, in_a_scene, maker_of, merged_rules,
};
use crate::filter;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret;
use crate::state::State;
use crate::table::{Capability, GameTable};

mod casters;
mod changes;
mod chosen;
mod nth;
mod own;
mod raises;
pub(super) mod started;
use casters::is_for_caster;
use changes::CostChanges;
use chosen::{accepts_with_chosen, reads_chosen};
pub(crate) use nth::{count_matching_casts, would_be_the_nth};
use own::own_changes;
use raises::targeted;
pub(crate) use raises::{Raise, TargetPrices, lowers_per_target, targets_only_raise};

/// `cost`, the total cost of the spell `face` would be before the rule changes in force
/// ([`crate::cast`]'s `spell_cost`), as those that change what casting it costs `player`
/// leave it, as "Noncreature spells cost {1} more to cast." does. `spell` is the card being
/// cast, "this" of its own abilities, and `costs` the options it is or would be cast with, which
/// "if it's bargained" of one of them asks for. While the game's cards make no such change, one test
/// and `cost` as it was.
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
        changed_cost(s, t, of_kind, player, spell, face, costs, x, cost, 0)
    }
}

/// [`spell_cost`] with `less` generic mana taken off as well, which the caster chose a reduction
/// for as they cast it: an emerge or harmonize cost, or permanents sacrificed. It is one of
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
    less: u64,
) -> Result<ManaCost<u64, S>, Full> {
    let of_kind = t.rules_of(RuleKind::SpellCost);
    if !of_kind.is_empty() {
        return changed_cost(s, t, of_kind, player, spell, face, costs, x, cost, less);
    }
    if cost.hybrid.has_monocolored() {
        Ok(crate::mana::reduced_cost(cost, cost.generic, less, 0))
    } else {
        cost.generic = cost.generic.saturating_sub(less);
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
                if matches!(spells, Filter::Any)
                    && !change.counts_targets()
                    && !matches!(
                        change,
                        SpellCost::LessForKind(..)
                            | SpellCost::LessBy(_)
                            | SpellCost::NextLessBy(_)
                            | SpellCost::MoreBy(_)
                            | SpellCost::LessManaForEach(_)
                            | SpellCost::LessPerSharedCardType(_)
                    )
                {
                    any.add(change, 0);
                } else {
                    active[len] = Some((id, slot));
                    len += 1;
                }
            }
        }
        if t.can(Capability::EmblemStatics)
            && !add_emblem_rules(s, t, player, rules, &mut any, &mut active, &mut len)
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
    pub(crate) fn last_x_cost_drop(&self, t: &GameTable, face: &Face) -> Option<u64> {
        if face.cost.x == 0 {
            return None;
        }
        let drop_at = |rule: &vellum_card::RuleChange| {
            let Governed::SpellCosts { spells, change, .. } = rule.what else {
                return None;
            };
            last_drop_in_filter(spells, spells, face, change)
        };
        let external = if self.overflow {
            t.rules_of(RuleKind::SpellCost)
                .iter()
                .filter_map(|id| drop_at(t.rule(id)))
                .max()
        } else {
            (self.active[..usize::from(self.len)].iter().flatten())
                .map(|&(id, _)| id)
                .chain(self.started.iter())
                .filter_map(|id| drop_at(t.rule(id)))
                .max()
        };
        let own = face
            .abilities
            .iter()
            .filter(|ability| ability.is_static_on_the_stack())
            .filter_map(|ability| ability.rule().and_then(drop_at))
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
            return changed_cost(s, t, rules, player, spell, face, costs, x, cost, 0);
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
            let applies = if !cast_from_its_zone(s, t, player, spell, spells) {
                false
            } else if reads_chosen(t, spells) {
                accepts_with_chosen(s, t, *source, spell, face, spells, spelled, x)
            } else if spells.reads_spell_targets() {
                let controller = s.derived(*source).controller;
                let targets = chosen(s, spell);
                targeted(s, t, spells, face, spelled, x, *source, controller, targets)
            } else {
                accepts_spelled(spells, face, spelled, x)
            };
            if applies && changes::for_cast(change, t, face, costs) {
                let by = match change {
                    SpellCost::LessBy(_)
                    | SpellCost::NextLessBy(_)
                    | SpellCost::MoreBy(_)
                    | SpellCost::LessManaForEach(_)
                    | SpellCost::LessPerSharedCardType(_) => {
                        let controller = s.derived(*source).controller;
                        let types = types_of(face, spelled);
                        count_of(s, t, *source, controller, player, types, change)?
                    }
                    SpellCost::LessPerTarget(_) | SpellCost::MorePerTarget(_) => {
                        changes::different_targets(chosen(s, spell))
                    }
                    SpellCost::More(_)
                    | SpellCost::Less(_)
                    | SpellCost::LessForKind(..)
                    | SpellCost::AtLeast(_)
                    | SpellCost::LessMana(_)
                    | SpellCost::LessColoredMana(_)
                    | SpellCost::PerExtraTarget(_)
                    | SpellCost::LessIfTargetController { .. }
                    | SpellCost::Life(_) => 0,
                };
                changes.add(change, by);
            }
        }
        Ok(changes.apply(cost))
    }
}

/// Whether a spell that `change` applied to if `before`, and applies to if `after`, now costs less.
const fn is_drop(change: SpellCost, before: bool, after: bool) -> bool {
    match change {
        SpellCost::Less(_)
        | SpellCost::LessForKind(..)
        | SpellCost::LessBy(_)
        | SpellCost::NextLessBy(_)
        | SpellCost::LessMana(_)
        | SpellCost::LessColoredMana(_)
        | SpellCost::LessManaForEach(_)
        | SpellCost::LessPerTarget(_)
        | SpellCost::LessIfTargetController { .. }
        | SpellCost::LessPerSharedCardType(_) => !before && after,
        SpellCost::More(_)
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
                let (before, after) = (accepts(whole, face, x - 1), accepts(whole, face, *x));
                is_drop(change, before, after)
            };
            (changes.iter())
                .filter_map(|value| value.checked_sub(least).filter(|&more| more > 0))
                .map(|more| more.div_ceil(u64::from(face.cost.x)))
                .filter(drops)
                .max()
        }
        Filter::Not(inner) => last_drop_in_filter(*inner, whole, face, change),
        Filter::All(filters) | Filter::AnyOf(filters) => filters
            .iter()
            .filter_map(|&inner| last_drop_in_filter(inner, whole, face, change))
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
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredUnderYouThisTurn
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::CouldBeTargetedBy(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Renowned
        | Filter::Suspected
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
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
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasAdventure
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFromOwnersHand
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::Targets { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::InZone(_)
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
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
/// ([`State::cast_from`]) in a game with a card that asks. "Your graveyard" is the caster's
/// own, so a spell cast from another player's is not one of these, but it is one of the spells
/// cast "from graveyards".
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
        (s.cast_from(spell), object.owner() == Some(player))
    } else {
        (Some(object.zone()), s.holds(player, spell))
    };
    let mut accepted = false;
    spells.for_each_cast_zone(&mut |zone, anyones| {
        accepted |= from == Some(zone) && (own || anyones || zone == Zone::Exile);
    });
    accepted
}

/// The dynamic amount, with the object in `slot` as "this". A reduction reads the source's
/// controller as "you", and a tax reads the spell's caster. `types` are the spell's card types,
/// which a reduction for each one it shares with some objects counts.
#[inline]
fn count_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    controller: Seat,
    caster: Seat,
    types: Types,
    change: SpellCost,
) -> Result<u32, Full> {
    match change {
        SpellCost::LessBy(amount)
        | SpellCost::NextLessBy(amount)
        | SpellCost::LessManaForEach((_, amount)) => {
            interpret::amount_for(s, t, slot, controller, *amount)
        }
        SpellCost::MoreBy(&Amount::Tally(
            Players::You,
            vellum_card::Tally::SpellsCast,
            vellum_card::Span::ThisTurn,
        )) => Ok(s
            .counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, caster)
            .to_u32_saturating()),
        SpellCost::MoreBy(amount) => interpret::amount_for(s, t, slot, caster, *amount),
        SpellCost::LessPerSharedCardType(objects) => {
            let theirs = interpret::types_among_for(s, t, slot, controller, *objects);
            Ok(types.intersection(theirs).0.count_ones())
        }
        SpellCost::More(_)
        | SpellCost::Less(_)
        | SpellCost::LessForKind(..)
        | SpellCost::AtLeast(_)
        | SpellCost::LessMana(_)
        | SpellCost::LessColoredMana(_)
        | SpellCost::PerExtraTarget(_)
        | SpellCost::Life(_)
        | SpellCost::LessPerTarget(_)
        | SpellCost::MorePerTarget(_)
        | SpellCost::LessIfTargetController { .. } => Ok(0),
    }
}

/// The card types of the spell `face` would be.
#[inline]
fn types_of(face: &Face, spelled: Option<&Spelled>) -> Types {
    spelled.map_or(face.types, |c| c.types)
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

/// [`spell_cost`] while the game's cards make a change of what a spell costs: each
/// permanent whose static ability makes one of `rules` for `player`, whose condition holds
/// and whose filter accepts the spell changes it. "Each opponent" and "you" are read for
/// the permanent's controller (see [CR 109.5]): "For a static ability, this is the current
/// controller of the object it's on." Casting applies these changes in order (see [CR 601.2f]):
/// "The total cost is the mana cost or alternative cost (as determined in rule 601.2b), plus all
/// additional costs and cost increases, and minus all cost reductions. If multiple cost
/// reductions apply, the player may apply them in any order. If the mana component of the
/// total cost is reduced to nothing by cost reduction effects, it is considered to be {0}.
/// It can't be reduced to less than {0}." Then the greatest floor: "Once the total cost is
/// determined, any effects that directly affect the total cost are applied." A reduction
/// by generic mana leaves colored and hybrid symbols as they are (see [CR 118.7a]): "Effects that reduce a cost by an
/// amount of generic mana affect only the generic mana component of that cost. They can't affect
/// the colored or colorless mana components of that cost."
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn changed_cost<L: Layout, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
    cost: ManaCost<u64, S>,
    less: u64,
) -> Result<ManaCost<u64, S>, Full> {
    let mut changes = CostChanges::default();
    changes.less = less;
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
        return Ok(changes.apply(cost));
    }
    let mut matching = Rules::NONE;
    for id in rules.iter() {
        let Governed::SpellCosts { spells, change, .. } = t.rule(id).what else {
            unreachable!("a rule change about what a spell costs");
        };
        if changes::for_cast(change, t, face, costs)
            && (reads_chosen(t, spells)
                || spells.reads_spell_targets()
                || accepts_spelled(spells, face, spelled, x)
                    && cast_from_its_zone(s, t, player, spell, spells))
        {
            matching = matching.with(id);
        }
    }
    if matching.is_empty() {
        return Ok(changes.apply(cost));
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
                && (!reads_chosen(t, spells)
                    || accepts_with_chosen(s, t, slot, spell, face, spells, spelled, x))
                && (!spells.reads_spell_targets() || {
                    let targets = chosen(s, spell);
                    targeted(s, t, spells, face, spelled, x, slot, d.controller, targets)
                })
                && cost_rule_holds(s, t, slot, id, lost)
            {
                let by = if change.counts_targets() {
                    changes::different_targets(chosen(s, spell))
                } else {
                    let types = types_of(face, spelled);
                    count_of(s, t, slot, d.controller, player, types, change)?
                };
                changes.add(change, by);
            }
        }
    }
    if t.can(Capability::EmblemStatics) {
        add_emblem_changes(s, t, player, matching, &mut changes);
    }
    Ok(changes.apply(cost))
}

/// Adds the spell-cost rule changes of each player's emblems that apply to `player` (see
/// [CR 114.4]): "Abilities of emblems function in the command zone." Returns `false` if `active`
/// overflows so the caller falls back to [`changed_cost`].
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "an emblem has one face, which never changes"
)]
fn add_emblem_rules<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: Rules,
    any: &mut CostChanges,
    active: &mut [Option<(RuleId, L::Slot)>; 8],
    len: &mut usize,
) -> bool {
    for holder in s.players().in_seat_order() {
        for (at, &card) in s.player(holder).emblems().iter().enumerate() {
            for ability in t.def(card).faces.iter().flat_map(|face| face.abilities) {
                let (vellum_card::AbilityKind::Static, Some(rule)) =
                    (ability.kind(), ability.rule())
                else {
                    continue;
                };
                let Some(id) = t.rule_id(rule).filter(|&id| rules.contains(id)) else {
                    continue;
                };
                if !filter::is_for(&rule.players, player, holder)
                    || !would_be_the_nth(s, t, id, player)
                {
                    continue;
                }
                crate::coverage::hit(ability);
                let Governed::SpellCosts { spells, change, .. } = rule.what else {
                    unreachable!("a rule change about what a spell costs");
                };
                if matches!(spells, Filter::Any) {
                    any.add(change, 0);
                } else {
                    if *len == active.len() {
                        return false;
                    }
                    let object = s
                        .emblem_object(holder, at)
                        .expect("each emblem is an object in the command zone");
                    active[*len] = Some((id, object.slot));
                    *len += 1;
                }
            }
        }
    }
    true
}

/// Adds the spell-cost changes of each player's emblems whose rule is in `matching` and applies
/// to `player` (see [CR 114.4]).
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "an emblem has one face, which never changes"
)]
fn add_emblem_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    matching: Rules,
    changes: &mut CostChanges,
) {
    for holder in s.players().in_seat_order() {
        for &card in s.player(holder).emblems() {
            for ability in t.def(card).faces.iter().flat_map(|face| face.abilities) {
                let (vellum_card::AbilityKind::Static, Some(rule)) =
                    (ability.kind(), ability.rule())
                else {
                    continue;
                };
                let Some(id) = t.rule_id(rule).filter(|&id| matching.contains(id)) else {
                    continue;
                };
                let Governed::SpellCosts { change, .. } = rule.what else {
                    unreachable!("a rule change about what a spell costs");
                };
                if filter::is_for(&rule.players, player, holder)
                    && would_be_the_nth(s, t, id, player)
                {
                    crate::coverage::hit(ability);
                    changes.add(change, 0);
                }
            }
        }
    }
}

/// The targets chosen so far for `spell`, if it is on the stack being cast or cast: none
/// before it is (see [CR 601.2c]): "The player announces their choice of an appropriate object
/// or player for each target the spell requires."
///
/// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
fn chosen<L: Layout>(s: &State<L>, spell: L::Slot) -> &[Target<L>] {
    s.spell(s.object_ref(spell))
        .and_then(|spell| s.spell_entry(spell))
        .map_or(&[], |entry| Queue::as_slice(&entry.targets))
}
