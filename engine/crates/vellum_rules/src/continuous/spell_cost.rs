//! Spell-cost rule changes (see [CR 601.2f]): per-decision cache and fallback scan.
//!
//! Implements: none. Computes spell-cost modifications from rule changes.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use crate::state::Target;
use vellum_card::mana::SymbolCount;
use vellum_card::{Amount, Face, Filter, Governed, ManaCost, Players, SpellCost, Zone};
use vellum_card::{Comparison, Stat, StatValue};
use vellum_kernel::layout::UnsignedNumber as _;
use vellum_kernel::layout::{Layout, Queue};
use vellum_kernel::rule_changes::{RuleId, RuleKind, Rules};
use vellum_kernel::trackers::Count;

use super::rule_change::{accepts, in_a_scene, maker_of, merged_rules};
use crate::filter;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret;
use crate::state::State;
use crate::table::{Capability, GameTable};

mod changes;
use changes::CostChanges;

/// `cost`, the total cost of the spell `face` would be before the rule changes in force
/// ([`crate::cast`]'s `spell_cost`), as those that change what casting it costs `player`
/// leave it, as "Noncreature spells cost {1} more to cast." does. `spell` is the card being
/// cast, "this" of its own abilities. While the game's cards make no such change, one test
/// and `cost` as it was.
#[inline]
#[allow(clippy::too_many_arguments)]
pub fn spell_cost<L: Layout, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    x: u64,
    cost: ManaCost<u64, S>,
) -> Result<ManaCost<u64, S>, Full> {
    let of_kind = t.rules_of(RuleKind::SpellCost);
    let cost = if of_kind.is_empty() {
        cost
    } else {
        changed_cost(s, t, of_kind, player, spell, face, x, cost)?
    };
    // "Mana of any type can be spent to cast those spells", of the total as it stands. A cost
    // whose Phyrexian symbols are not yet chosen keeps them, to be paid with life or with mana
    // (see CR 107.4f).
    if t.can_either(Capability::CastsExiled, Capability::AnyTypeMana)
        && cost.phyrexian() == 0
        && s.paid_with_any_type(s.object_ref(spell))
    {
        return Ok(cost.as_any_type());
    }
    Ok(cost)
}

/// Active spell-cost rule changes for one player in one state, cached once per decision.
pub(crate) struct SpellCosts<L: Layout> {
    any: CostChanges,
    active: [Option<(RuleId, L::Slot)>; 8],
    len: u8,
    overflow: bool,
}

impl<L: Layout> SpellCosts<L> {
    /// Scans the battlefield once for active [`RuleKind::SpellCost`] rules affecting `player`.
    #[cold]
    #[inline(never)]
    pub(crate) fn of(s: &State<L>, t: &GameTable, player: Seat) -> Self {
        let rules = t.rules_of(RuleKind::SpellCost);
        let (mut any, mut active, mut len) = (CostChanges::default(), [None; 8], 0usize);
        if rules.is_empty() || first_spell_has_no_tax(s, t, player, rules) {
            return SpellCosts {
                any,
                active,
                len: 0,
                overflow: false,
            };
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
                if !filter::is_for(&rule.players, player, d.controller)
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
                    return SpellCosts {
                        any,
                        active,
                        len: 0,
                        overflow: true,
                    };
                }
                // Other dynamic amounts still need the permanent that makes the rule.
                if matches!(spells, Filter::Any)
                    && !matches!(change, SpellCost::LessBy(_) | SpellCost::MoreBy(_))
                {
                    any.add(change, 0);
                } else {
                    active[len] = Some((id, slot));
                    len += 1;
                }
            }
        }
        SpellCosts {
            any,
            active,
            len: u8::try_from(len).expect("at most 8 active spell-cost rules"),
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
            self.active[..usize::from(self.len)]
                .iter()
                .flatten()
                .filter_map(|&(id, _)| drop_at(t.rule(id)))
                .max()
        };
        let own = face
            .abilities
            .iter()
            .filter(|ability| ability.zones().contains(Zone::Stack))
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
        x: u64,
        cost: ManaCost<u64>,
    ) -> Result<ManaCost<u64>, Full> {
        if self.overflow {
            let rules = t.rules_of(RuleKind::SpellCost);
            return changed_cost(s, t, rules, player, spell, face, x, cost);
        }
        let mut changes = self.any;
        let own = t.can(Capability::SelfCostReduction);
        if self.len == 0 && changes.is_none() && !own {
            return Ok(cost);
        }
        if own {
            own_changes(s, t, player, spell, face, x, &mut changes)?;
        }
        for (id, source) in self.active[..usize::from(self.len)].iter().flatten() {
            let Governed::SpellCosts { spells, change, .. } = t.rule(*id).what else {
                unreachable!("a rule change about what a spell costs");
            };
            let applies = if !cast_from_its_zone(s, t, player, spell, spells) {
                false
            } else if spells == Filter::Chosen(vellum_card::ChosenKind::CardName) {
                has_chosen_name(s, t, *source, spell, face)
            } else if spells.reads_spell_targets() {
                let controller = s.derived(*source).controller;
                targeted(s, t, spells, face, x, *source, controller, chosen(s, spell))
            } else {
                accepts(spells, face, x)
            };
            if applies {
                let by = match change {
                    SpellCost::LessBy(_) | SpellCost::MoreBy(_) => {
                        count_of(s, t, *source, s.derived(*source).controller, player, change)?
                    }
                    SpellCost::More(_)
                    | SpellCost::Less(_)
                    | SpellCost::AtLeast(_)
                    | SpellCost::LessMana(_)
                    | SpellCost::PerExtraTarget(_) => 0,
                };
                changes.add(change, by);
            }
        }
        Ok(changes.apply(cost))
    }
}

/// A composed mana-value predicate can change only at one of its leaf thresholds.
fn last_drop_in_filter(
    filter: Filter,
    whole: Filter,
    face: &Face,
    change: SpellCost,
) -> Option<u64> {
    match filter {
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::AtMost,
            value: StatValue::Number(n),
        } => {
            let remaining = u64::try_from(n).ok()?.checked_sub(face.cost.total(0))?;
            let x = remaining / u64::from(face.cost.x) + 1;
            let before = accepts(whole, face, x - 1);
            let after = accepts(whole, face, x);
            match change {
                SpellCost::Less(_) | SpellCost::LessBy(_) | SpellCost::LessMana(_) => {
                    (!before && after).then_some(x)
                }
                SpellCost::More(_)
                | SpellCost::MoreBy(_)
                | SpellCost::AtLeast(_)
                | SpellCost::PerExtraTarget(_) => (before && !after).then_some(x),
            }
        }
        Filter::Not(inner) => last_drop_in_filter(*inner, whole, face, change),
        Filter::All(filters) | Filter::AnyOf(filters) => filters
            .iter()
            .filter_map(|&inner| last_drop_in_filter(inner, whole, face, change))
            .max(),
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Keywords(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::Tapped
        | Filter::EnteredThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::AttachedTo(_)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::Stat { .. }
        | Filter::Renowned
        | Filter::GreatestOfController(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Saddled
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::Multicolored
        | Filter::SharesCreatureTypeWithThis
        | Filter::Targets { .. }
        | Filter::ManaCostIs(_)
        | Filter::InZone(_)
        | Filter::Attacking
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked => None,
    }
}

/// Whether `player` casts `spell` from the zone `spells` asks for ([`Filter::cast_zone`]), as
/// "Spells you cast from your graveyard" does; true of a filter that asks for none. A card
/// that is not on the stack yet would be cast from where it is, and a spell remembers its zone
/// ([`State::cast_from`]) in a game with a card that asks. "Your graveyard" is the caster's
/// own, so a spell cast from another player's is not one of these.
#[inline]
fn cast_from_its_zone<L: Layout>(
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
    let Some(zone) = spells.cast_zone() else {
        return true;
    };
    let object = s.object(spell);
    let (from, own) = if object.zone() == Zone::Stack {
        (s.cast_from(spell), object.owner() == Some(player))
    } else {
        (Some(object.zone()), s.holds(player, spell))
    };
    from == Some(zone) && (own || zone == Zone::Exile)
}

/// Checks the name of the spell face being cast. Before casting, that face may differ
/// from the one the card has in its current zone (see [CR 709.3b]): "While on the stack,
/// only the characteristics of the half being cast exist." A fused spell has both halves' names
/// (see [CR 709.4a]): "An object has the chosen name if one of its names is the chosen name."
/// When showing the cost of a card in hand, check the face whose cost is displayed.
///
/// [CR 709.3b]: https://yawgatog.com/resources/magic-rules/#R7093b
/// [CR 709.4a]: https://yawgatog.com/resources/magic-rules/#R7094a
#[cold]
#[inline(never)]
fn has_chosen_name<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
    spell: L::Slot,
    face: &Face,
) -> bool {
    s.chosen(source)
        .and_then(|chosen| chosen.card_name(t))
        .is_some_and(|name| {
            if s.object(spell).zone() == Zone::Stack {
                s.has_name(t, spell, name)
            } else {
                s.copiable(spell).has_name_as_spell(t, face, name)
            }
        })
}

/// The dynamic amount, with the object in `slot` as "this". A reduction reads the source's
/// controller as "you", and a tax reads the spell's caster.
#[inline]
fn count_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    controller: Seat,
    caster: Seat,
    change: SpellCost,
) -> Result<u32, Full> {
    match change {
        SpellCost::LessBy(amount) => interpret::amount_for(s, t, slot, controller, *amount),
        SpellCost::MoreBy(&Amount::Tally(
            Players::You,
            vellum_card::Tally::SpellsCast,
            vellum_card::Span::ThisTurn,
        )) => Ok(s
            .counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, caster)
            .to_u32_saturating()),
        SpellCost::MoreBy(amount) => interpret::amount_for(s, t, slot, caster, *amount),
        SpellCost::More(_)
        | SpellCost::Less(_)
        | SpellCost::AtLeast(_)
        | SpellCost::LessMana(_)
        | SpellCost::PerExtraTarget(_) => Ok(0),
    }
}

/// Adds the changes the spell's own static abilities make to what it costs, as affinity does
/// (see [CR 702.41a]): "Affinity is a static ability that functions while the spell with
/// affinity is on the stack." The spell is on the stack as its cost is determined (see
/// [CR 601.2a]): "a player first moves that card (or that copy of a card) from where it is to
/// the stack." A check of whether it could be cast reads them of the card where it is, as it
/// would be read there. They count as the cost is determined and are locked in with it (see
/// [CR 601.2f]): "Then the resulting total cost becomes “locked in.” If effects would change
/// the total cost after this time, they have no effect."
///
/// [CR 702.41a]: https://yawgatog.com/resources/magic-rules/#R70241a
/// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn own_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    x: u64,
    changes: &mut CostChanges,
) -> Result<(), Full> {
    for ability in face.abilities {
        let Some(rule) = ability.rule() else {
            continue;
        };
        let Governed::SpellCosts { spells, change, .. } = rule.what else {
            continue;
        };
        // Only an ability that functions on the stack changes its own spell's cost. A
        // permanent's rule about other spells may have a filter that means nothing here, as
        // "Spells with the chosen name cost {3} more to cast." has before a name is chosen
        // (see CR 113.6: "Abilities of all other objects usually function only while that
        // object is on the battlefield.").
        if !ability.zones().contains(Zone::Stack) {
            continue;
        }
        // "If it targets a creature with flying" asks for the targets chosen so far, none
        // before the spell is cast ([`target_raise`] finds what choosing some would change).
        let applies = if spells.reads_spell_targets() {
            targeted(s, t, spells, face, x, spell, player, chosen(s, spell))
        } else {
            accepts(spells, face, x)
        };
        let applies = applies && cast_from_its_zone(s, t, player, spell, spells);
        if !filter::is_for(&rule.players, player, player)
            || !applies
            || !t
                .rule_id(rule)
                .is_none_or(|id| would_be_the_nth(s, t, id, player))
            || !interpret::condition_holds_for(s, t, spell, player, ability)
        {
            continue;
        }
        #[cfg(debug_assertions)]
        crate::coverage::hit(ability);
        let by = count_of(s, t, spell, player, player, change)?;
        changes.add(change, by);
    }
    Ok(())
}

#[inline]
fn cost_rule_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    id: RuleId,
    lost: bool,
) -> bool {
    let holds = if !lost {
        t.rule_condition(id).is_none_or(|c| {
            interpret::without_a_scene(s, slot, c).unwrap_or_else(|| in_a_scene(s, t, slot, id))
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

/// Whether the next spell `player` casts that the filter of `id` accepts is the one it is about:
/// always, but for a change to only the nth such spell each turn ("the first non-Lemur creature
/// spell with flying you cast during each of your turns", "the first spell each player casts
/// during each of their turns may be cast without paying its mana cost"). The spell whose cost is being
/// determined has yet to become cast, so it is not among those counted (see [CR 601.2i]):
/// "Once the steps described in 601.2a-h are completed ... the spell becomes cast."
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
#[inline]
pub(crate) fn would_be_the_nth<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    id: RuleId,
    player: Seat,
) -> bool {
    let (Governed::SpellCosts { nth: Some(nth), .. }
    | Governed::AlternativeCost { nth: Some(nth), .. }) = t.rule(id).what
    else {
        return true;
    };
    s.matching_cast(t, id, player).to_u64() + 1 == u64::from(nth)
}

/// Counts `spell`, with `face`, that `player` just cast with `x` for each rule change that is about
/// the nth such spell of a turn ([`would_be_the_nth`]), whether or not a permanent that says it
/// is on the battlefield yet: "the first ... spell you cast during each of your turns" is the
/// first of the turn, not the first since the permanent arrived. Out of line: only a game with
/// such a card comes here.
#[cold]
#[inline(never)]
pub(crate) fn count_matching_casts<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    x: u64,
) -> Result<(), Full> {
    for id in t.rules_counting_spells().iter() {
        let (Governed::SpellCosts { spells, .. } | Governed::AlternativeCost { spells, .. }) =
            t.rule(id).what
        else {
            unreachable!("a rule change about what a spell costs");
        };
        if accepts(spells, face, x) && cast_from_its_zone(s, t, player, spell, spells) {
            s.count_matching(t, id, player)?;
        }
    }
    Ok(())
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
    x: u64,
    cost: ManaCost<u64, S>,
) -> Result<ManaCost<u64, S>, Full> {
    let mut changes = CostChanges::default();
    if t.can(Capability::SelfCostReduction) {
        own_changes(s, t, player, spell, face, x, &mut changes)?;
    }
    if first_spell_has_no_tax(s, t, player, rules) {
        return Ok(changes.apply(cost));
    }
    let mut matching = Rules::NONE;
    for id in rules.iter() {
        let Governed::SpellCosts { spells, .. } = t.rule(id).what else {
            unreachable!("a rule change about what a spell costs");
        };
        if spells == Filter::Chosen(vellum_card::ChosenKind::CardName)
            || spells.reads_spell_targets()
            || accepts(spells, face, x) && cast_from_its_zone(s, t, player, spell, spells)
        {
            matching = matching.with(id);
        }
    }
    if matching.is_empty() {
        return Ok(changes.apply(cost));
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
            if filter::is_for(&rule.players, player, d.controller)
                && would_be_the_nth(s, t, id, player)
                && (spells != Filter::Chosen(vellum_card::ChosenKind::CardName)
                    || has_chosen_name(s, t, slot, spell, face))
                && (!spells.reads_spell_targets()
                    || targeted(s, t, spells, face, x, slot, d.controller, chosen(s, spell)))
                && cost_rule_holds(s, t, slot, id, lost)
            {
                let by = count_of(s, t, slot, d.controller, player, change)?;
                changes.add(change, by);
            }
        }
    }
    Ok(changes.apply(cost))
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

/// Whether a rule's `spells`, which asks what a spell targets ([`Filter::Targets`]), accepts
/// the spell with `face` whose targets are `targets`, for the rule's maker `source` and its
/// controller `you`. The rest of the filter asks only for the spell's characteristics
/// ([`accepts`]). The total cost is determined after the targets are announced (see
/// [CR 601.2f]): "The player determines the total cost of the spell."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn targeted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spells: Filter,
    face: &Face,
    x: u64,
    source: L::Slot,
    you: Seat,
    targets: &[Target<L>],
) -> bool {
    let read = |f: Filter| targeted(s, t, f, face, x, source, you, targets);
    match spells {
        Filter::Targets { what, only } => filter::targets_match(
            s,
            t,
            targets,
            what,
            only,
            you,
            &s.words_of(source),
            filter::source_as_x(source),
        ),
        Filter::Not(inner) => !read(*inner),
        Filter::All(filters) => filters.iter().all(|&f| read(f)),
        Filter::AnyOf(filters) => filters.iter().any(|&f| read(f)),
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Keywords(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::Tapped
        | Filter::EnteredThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::AttachedTo(_)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::Stat { .. }
        | Filter::Renowned
        | Filter::GreatestOfController(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Saddled
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::Multicolored
        | Filter::SharesCreatureTypeWithThis
        | Filter::ManaCostIs(_)
        | Filter::InZone(_)
        | Filter::Attacking
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked => accepts(spells, face, x),
    }
}

/// How much the rules that change what a spell costs by what it targets add to the generic
/// mana of casting `face` of `spell` for `player` were its targets `targets`, less what they
/// take away, the spell's own abilities among them: what choosing a target would change of the total cost being determined (see
/// [CR 601.2f]), which the caster must be able to pay (see [CR 601.2h]): "The player pays the
/// total cost."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[cold]
#[inline(never)]
pub(crate) fn target_raise<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: Option<L::Slot>,
    face: &Face,
    x: u64,
    targets: &[Target<L>],
) -> Result<i64, Full> {
    let mut changes = CostChanges::default();
    if t.can(Capability::SelfCostReduction)
        && let Some(spell) = spell
    {
        for ability in face.abilities {
            if let Some(rule) = ability.rule()
                && let Governed::SpellCosts { spells, change, .. } = rule.what
                && spells.reads_spell_targets()
                && ability.zones().contains(Zone::Stack)
                && filter::is_for(&rule.players, player, player)
                && targeted(s, t, spells, face, x, spell, player, targets)
                && interpret::condition_holds_for(s, t, spell, player, ability)
            {
                let by = count_of(s, t, spell, player, player, change)?;
                changes.add(change, by);
            }
        }
    }
    let rules = t.rules_of(RuleKind::SpellCost);
    let lost = s.any_abilities_lost();
    for (slot, d) in s.permanents_with_derived() {
        for id in s.definition(slot).rules(t).common(rules).iter() {
            let rule = t.rule(id);
            let Governed::SpellCosts { spells, change, .. } = rule.what else {
                unreachable!("a rule change about what a spell costs");
            };
            if spells.reads_spell_targets()
                && filter::is_for(&rule.players, player, d.controller)
                && targeted(s, t, spells, face, x, slot, d.controller, targets)
                && cost_rule_holds(s, t, slot, id, lost)
            {
                let by = count_of(s, t, slot, d.controller, player, change)?;
                changes.add(change, by);
            }
        }
    }
    let wide = |n: u64| i64::try_from(n).unwrap_or(i64::MAX);
    Ok(wide(changes.more).saturating_sub(wide(changes.less_in_all())))
}

/// Whether every rule in the game that changes what a spell costs by what it targets can only
/// raise the cost ([`target_raise`]), so an unpayable partial target choice cannot become
/// payable by choosing more targets.
#[cold]
#[inline(never)]
pub(crate) fn targets_only_raise(t: &GameTable) -> bool {
    t.rules_of(RuleKind::SpellCost).iter().all(|id| {
        let Governed::SpellCosts { spells, change, .. } = t.rule(id).what else {
            return true;
        };
        !spells.reads_spell_targets() || matches!(change, SpellCost::More(_) | SpellCost::MoreBy(_))
    })
}
