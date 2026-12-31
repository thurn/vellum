//! The changes static abilities make to what activating other sources' activated abilities
//! costs ([`vellum_card::AbilityCost`]), as "Enchanted artifact's activated abilities cost {2}
//! less to activate." and "Activated abilities of sources with the chosen name cost {2} more to
//! activate." say.
//!
//! Implements: none. Finds the cost changes that an activation's total cost counts.

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_card::{
    AbilityCost, AbilitySources, CostedAbilities, Filter, Limit, ManaCost, Span, Types, Zone,
    names_maker,
};
use vellum_kernel::Number as _;
use vellum_kernel::layout::UnsignedNumber;
use vellum_kernel::trackers::Count;

use super::rule_change::{self, maker_of, object_rules, own_condition_holds};
use crate::card::{Ability, AbilityKind, Words};
use crate::filter::{self, Evaluate};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{CounterKind, RuleKind, Rules, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};

/// When the player begins to activate the ability whose cost is read, among those of the turn: what
/// decides whether it is the first ([`CostedAbilities::FirstEachTurn`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Begins {
    /// It would be the next one, which the game has not counted yet.
    Now,
    /// It has begun, and the game counted it ([`artifact_ability_begun`]).
    Counted,
    /// After another ability of an artifact, so it is not the first.
    Later,
}

/// The changes the static abilities in force make to what activating `ability` of the
/// object in `source` costs `player`: the generic mana they add and take off, each summed, with
/// those that leave a least mana apart from the others ([`vellum_card::AbilityCost`]).
/// None, and no search, in a game whose cards make no such change.
#[inline]
pub(crate) fn reductions<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
) -> Reductions {
    let rules = t.rules_of(RuleKind::AbilityCost);
    if rules.is_empty() {
        return Reductions::NONE;
    }
    reductions_in_force(s, t, player, source, ability, &[], Begins::Now)
}

/// [`reductions`] of an ability that `player` has begun to activate, which [`artifact_ability_begun`]
/// has counted already.
#[inline]
pub(crate) fn reductions_of_begun<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
) -> Reductions {
    if t.rules_of(RuleKind::AbilityCost).is_empty() {
        return Reductions::NONE;
    }
    reductions_in_force(s, t, player, source, ability, &[], Begins::Counted)
}

/// Counts an activated ability of the object in `source`, a mana ability or not, that `player`
/// begins to activate, if the object is an artifact on the battlefield: "an artifact" alone means
/// a permanent (see CR 109.2). In a game with no card about the first of a turn
/// ([`CostedAbilities::FirstEachTurn`]), one load of the table.
#[inline]
pub(crate) fn artifact_ability_begun<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
) -> Result<(), Full> {
    if t.tally_place(Count::ArtifactActivations, Span::ThisTurn)
        .is_none()
    {
        return Ok(());
    }
    count_artifact_ability(s, t, player, source)
}

/// [`artifact_ability_begun`] for a mana ability of the object in `source`, which its controller
/// activates. The player is read only in a game that counts, since lands are tapped all the time.
#[inline]
pub(crate) fn mana_ability_begun<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    source: L::Slot,
) -> Result<(), Full> {
    if t.tally_place(Count::ArtifactActivations, Span::ThisTurn)
        .is_some()
        && let Some(player) = s.controller_or_owner(source)
    {
        count_artifact_ability(s, t, player, source)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn count_artifact_ability<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
) -> Result<(), Full> {
    if s.object(source).on_battlefield() && s.types(t, source).intersects(Types::ARTIFACT) {
        s.count(t, Count::ArtifactActivations, player)?;
        // A static ability may read a count of the turn, and announcing the ability goes on.
        super::layers::rederive(s, t)?;
    }
    Ok(())
}

/// Whether a card of the game reduces a cost by what an activation targets, so that targets
/// are looked through for it.
#[inline]
pub(crate) fn any_aimed(t: &GameTable) -> bool {
    let rules = t.rules_of(RuleKind::AbilityCost);
    !rules.is_empty() && aimed_among(t, rules)
}

#[cold]
#[inline(never)]
fn aimed_among(t: &GameTable, rules: Rules) -> bool {
    rules.iter().any(|id| {
        (t.rule(id).what.ability_cost()).is_some_and(|(cost, _)| cost.targeting.is_some())
    })
}

/// Whether a card of the game raises a cost by what an activation targets.
#[inline]
pub(crate) fn any_aimed_increase(t: &GameTable) -> bool {
    any_aimed(t) && raised_among(t, t.rules_of(RuleKind::AbilityCost))
}

#[cold]
#[inline(never)]
fn raised_among(t: &GameTable, rules: Rules) -> bool {
    rules.iter().any(|id| {
        (t.rule(id).what.ability_cost())
            .is_some_and(|(cost, _)| cost.targeting.is_some() && cost.more > 0)
    })
}

/// Whether what `ability` targets may change its cost: by a rule that reads the targets
/// ([`any_aimed`]) or by its own words ([`Ability::aimed_cost_reduction`],
/// [`vellum_card::Cost::reads_target`]).
#[inline]
pub(crate) fn may_be_aimed(t: &GameTable, ability: &Ability) -> bool {
    ability.aimed_cost_reduction().is_some()
        || ability.target_reduction().is_some()
        || ability.cost().reads_target()
        || (any_aimed(t) && !ability.is_special_action())
}

/// The generic mana that reductions read from the targets ([`vellum_card::AbilityCost::targeting`])
/// take off activating `ability` of the object in `source` once `targets` are chosen for it
/// (see [CR 601.2f]): 0 for targets no filter accepts. Each permanent whose ability makes one makes
/// it once, however many of the targets its filter accepts, except that a reduction by a number of
/// the target adds up over them. [`reductions`] holds the others. The
/// ability's own reduction by its target is among them ("This ability costs {1} less to activate
/// for each color of the creature it targets."); one too large to count takes off all of the
/// generic mana.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub(crate) fn aimed_reduction<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
    targets: &[L::Slot],
) -> u32 {
    let own = ability.aimed_cost_reduction().map_or(0, |amount| {
        targets.iter().fold(0u32, |sum, &target| {
            let of = crate::interpret::amount_aimed(s, t, source, player, *amount, target);
            sum.saturating_add(of.unwrap_or(u32::MAX))
        })
    });
    // "This ability costs {1} less to activate if it targets a creature with power 3 or less."
    // Until all of its targets are chosen, not all of them are of the kind it names.
    let own = own.saturating_add(ability.target_reduction().map_or(0, |(generic, filter)| {
        let accepts = |&target: &L::Slot| accepts_target(s, t, player, filter, target);
        let accepted = if ability.reduces_for_all_targets() {
            targets.len() == fixed_targets(ability) && targets.iter().all(accepts)
        } else {
            targets.iter().any(accepts)
        };
        if accepted { u32::from(generic) } else { 0 }
    }));
    if targets.is_empty() || ability.is_special_action() || !any_aimed(t) {
        return own;
    }
    let rules = reductions_in_force(s, t, player, source, ability, targets, Begins::Counted).less;
    own.saturating_add(rules)
}

/// Whether `filter`, of an ability that `player` activates, accepts the permanent `target`.
pub(crate) fn accepts_target<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    filter: &Filter,
    target: L::Slot,
) -> bool {
    s.object(target).on_battlefield() && filter.matches(s, t, target, player, &Words::NONE)
}

/// How many targets an ability has whose every instance of "target" takes a fixed number of them,
/// as one does that is reduced for all of them ([`Ability::costs_less_if_all_targets`]).
fn fixed_targets(ability: &Ability) -> usize {
    (ability.targets().iter())
        .map(|spec| usize::from(spec.count))
        .sum()
}

/// Counts an activation by `player` whose `targets` are chosen and whose total cost is found, if one
/// of them is a creature that player controls. In a game with no card about the first such
/// activation of a turn ([`CostedAbilities::FirstTargetingOwnCreature`]), one load of the table.
#[inline]
pub(crate) fn own_creature_aimed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    targets: &[L::Slot],
) -> Result<(), Full> {
    let (count, span) = (Count::OwnCreatureAimed, Span::ThisTurn);
    let filter = &AbilityCost::OWN_CREATURE;
    if t.tally_place(count, span).is_some()
        && (targets.iter()).any(|&target| {
            s.object(target).on_battlefield() && filter.matches(s, t, target, player, &Words::NONE)
        })
    {
        s.count(t, count, player)?;
        super::layers::rederive(s, t)?;
    }
    Ok(())
}

/// The generic mana that increases read from the targets add to activating `ability` of the
/// object in `source` once `targets` are chosen for it (see [CR 601.2f]): each permanent whose
/// ability makes one adds it once, if any of the targets is one it names. The generic mana that the
/// ability's own cost asks for by its target ([`vellum_card::Cost::aimed_amounts`]) is among them,
/// and one too large to count is more than anyone can pay. 0 for no target.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub(crate) fn aimed_increase<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
    targets: &[L::Slot],
) -> u32 {
    let Some(&target) = targets.first() else {
        return 0;
    };
    let own = if ability.cost().reads_target() {
        ability.cost().aimed_amounts().fold(0u32, |sum, &amount| {
            let of = crate::interpret::amount_aimed(s, t, source, player, amount, target);
            sum.saturating_add(of.unwrap_or(u32::MAX))
        })
    } else {
        0
    };
    if ability.is_special_action() || !any_aimed_increase(t) {
        return own;
    }
    let rules = reductions_in_force(s, t, player, source, ability, targets, Begins::Counted).more;
    own.saturating_add(rules)
}

/// What [`reductions`] finds: generic mana added and taken off, and the least mana left by the
/// reductions that say "This effect can't reduce the mana in that cost to less than one mana.",
/// whose sum is `floored`. Such a floor limits its own reduction and no other, so the reductions
/// without one are summed in `less`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Reductions {
    pub(crate) more: u32,
    pub(crate) less: u32,
    pub(crate) floored: u32,
    pub(crate) min_mana: u8,
    /// {0} may be paid rather than the whole cost ([`CostedAbilities::free_costs`]).
    pub(crate) free: bool,
}

impl Reductions {
    pub(crate) const NONE: Reductions = Reductions {
        more: 0,
        less: 0,
        floored: 0,
        min_mana: 0,
        free: false,
    };

    /// `mana` with the increases added, before any reduction (see [CR 601.2f]): "The total cost
    /// is the mana cost or alternative cost (as determined in rule 601.2b), plus all additional
    /// costs and cost increases, and minus all cost reductions."
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    pub(crate) fn raised(self, mana: ManaCost) -> ManaCost {
        mana.map_generic(|n| n.saturating_add(u8::try_from(self.more).unwrap_or(u8::MAX)))
    }
}

/// [`reductions`] in a game whose cards make one. Each permanent whose static ability makes
/// one reads "you" for its own controller (see [CR 109.5]: "For a static ability, this is the
/// current controller of the object it's on."). A permanent that has lost that ability makes
/// none (see [CR 613.1f]), and one whose condition fails makes none. `begins` says whether the ability
/// is the first of the turn.
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
#[cold]
#[inline(never)]
#[allow(
    clippy::too_many_lines,
    reason = "one arm per kind of ability and of source"
)]
fn reductions_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
    aimed: &[L::Slot],
    begins: Begins,
) -> Reductions {
    let rules = t.rules_of(RuleKind::AbilityCost);
    let is_mana = ability.kind() == AbilityKind::Mana;
    let on_battlefield = s.object(source).zone() == Zone::Battlefield;
    let lost = s.abilities_may_be_lost();
    let mut out = Reductions::NONE;
    // A special action has a cost, but is no activated ability (see CR 116.2): only a rule about
    // plotting or foretelling cards from a hand changes one.
    let special = ability.is_special_action();
    let in_hand = special && s.object(source).zone() == Zone::Hand;
    let plots = in_hand && ability.is_plot();
    let foretells = in_hand && ability.is_foretell();
    if special && !plots && !foretells {
        return out;
    }
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(rules).iter() {
            let rule = t.rule(id);
            let Some((cost, by_amount)) = rule.what.ability_cost() else {
                unreachable!("a rule change about what an activation costs");
            };
            if cost.targeting.is_some() == aimed.is_empty()
                || !match cost.only {
                    CostedAbilities::Any | CostedAbilities::WithSymbols(_) => !special,
                    CostedAbilities::Equip => ability.is_equip(),
                    CostedAbilities::Exhaust => ability.limit() == Limit::Exhaust,
                    CostedAbilities::Boast => ability.limit() == Limit::Boast,
                    CostedAbilities::PowerUp => ability.limit() == Limit::PowerUp,
                    CostedAbilities::Loyalty => ability.is_loyalty(),
                    CostedAbilities::Plot => plots,
                    CostedAbilities::Foretell => foretells,
                    CostedAbilities::FirstForetellEachTurn => {
                        foretells
                            && s.counted(t, Count::CardsForetold, Span::ThisTurn, player)
                                .to_i64()
                                == 0
                    }
                    CostedAbilities::Ninjutsu => ability.is_ninjutsu(),
                    CostedAbilities::Cycling | CostedAbilities::FreeCycling => ability.is_cycling(),
                    // "During each of your turns", before the first is activated.
                    CostedAbilities::FirstPowerUpFree => {
                        ability.limit() == Limit::PowerUp
                            && s.turn().active() == player
                            && (s.counted(t, Count::PowerUpActivations, Span::ThisTurn, player))
                                .to_i64()
                                == 0
                    }
                    // "During your turn", before any other that aimed at such a creature. The one
                    // being activated is counted only once its cost is found.
                    CostedAbilities::FirstTargetingOwnCreature => {
                        is_first_aimed(s, t, player, d.controller)
                    }
                    CostedAbilities::FirstEachTurn => {
                        let before =
                            || s.counted(t, Count::ArtifactActivations, Span::ThisTurn, player);
                        match begins {
                            Begins::Now => before().to_i64() == 0,
                            Begins::Counted => before().to_i64() == 1,
                            Begins::Later => false,
                        }
                    }
                }
                || (is_mana && !cost.mana_abilities)
                || !filter::is_for(&rule.players, player, d.controller)
            {
                continue;
            }
            if let Some(filter) = cost.targeting
                && !(aimed.iter())
                    .any(|&target| aims_at(s, t, (maker, d.controller), filter, target))
            {
                continue;
            }
            let reaches = match cost.sources {
                AbilitySources::ChosenPermanent => s.chosen_as_entered(maker).contains(source),
                AbilitySources::AttachedTo => s.object(maker).attached_to() == Some(source),
                AbilitySources::Matching(sources) if names_maker(&sources) => source == maker,
                AbilitySources::Matching(sources) => {
                    on_battlefield
                        && sources.matches(s, t, source, d.controller, &s.words_of(maker))
                }
                AbilitySources::Others(sources) => {
                    on_battlefield
                        && (source != maker || s.multiplicity(maker) > 1)
                        && sources.matches(s, t, source, d.controller, &s.words_of(maker))
                }
                AbilitySources::GraveyardMatching(of) => in_graveyard(s, t, source, maker, of),
                AbilitySources::InZone(zone) => s.object(source).zone() == zone,
                AbilitySources::Any => true,
                AbilitySources::PowerUp => false,
                // In any zone, as "sources" says (see CR 109.2).
                AbilitySources::Named(_) => (s.chosen_names(t))
                    .any(|(chooser, name)| chooser == maker && s.has_name(t, source, name)),
            };
            if reaches
                && (!lost || maker_of(s, t, maker, id).is_some())
                && own_condition_holds(s, t, maker, id)
            {
                #[cfg(debug_assertions)]
                if let Some((_, ability)) = maker_of(s, t, maker, id) {
                    crate::coverage::hit(ability);
                }
                // Each of a stack of identical tokens makes the change, and of a stack that is
                // the source, each but the one activated is another permanent.
                let itself = source == maker && matches!(cost.sources, AbilitySources::Others(_));
                let makers = s.multiplicity(maker) - u64::from(itself);
                let makers = u32::try_from(makers).unwrap_or(u32::MAX);
                let less = by_amount.map_or(u32::from(cost.less), |amount| {
                    counted_over(s, t, (maker, d.controller), *amount, cost.targeting, aimed)
                });
                let less = less.saturating_mul(makers);
                let more = u32::from(cost.more).saturating_mul(makers);
                out.more = out.more.saturating_add(more);
                out.free |= cost.only.free_costs().is_some();
                if cost.min_mana > 0 {
                    out.floored = out.floored.saturating_add(less);
                    out.min_mana = out.min_mana.max(cost.min_mana);
                } else {
                    out.less = out.less.saturating_add(less);
                }
            }
        }
    }
    out
}

/// Whether an activation by `player` that targets a creature of theirs would be the first such of a
/// turn of `you`, who controls the permanent that lowers its cost. The one being activated is
/// counted only once its cost is found ([`own_creature_aimed`]).
fn is_first_aimed<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, you: Seat) -> bool {
    s.turn().active() == you
        && s.counted(t, Count::OwnCreatureAimed, Span::ThisTurn, player)
            .to_i64()
            == 0
}

/// [`counted`] for a change that names no target, or added up over those of `aimed` that its filter
/// `targeting` accepts.
fn counted_over<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: (L::Slot, Seat),
    amount: vellum_card::Amount,
    targeting: Option<&Filter>,
    aimed: &[L::Slot],
) -> u32 {
    let Some(filter) = targeting else {
        return counted(s, t, maker, amount, None);
    };
    (aimed.iter())
        .filter(|&&target| aims_at(s, t, maker, filter, target))
        .fold(0u32, |sum, &target| {
            sum.saturating_add(counted(s, t, maker, amount, Some(target)))
        })
}

/// The generic mana that a reduction by `amount` of the permanent in `maker`, controlled by `you`,
/// takes off. The amount reads that permanent as "this", and is never below 0. One too large to
/// count takes off all of the generic mana. A change that says what is targeted reads the target in
/// `aimed` ([`aimed_reduction`]).
fn counted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (maker, you): (L::Slot, Seat),
    amount: vellum_card::Amount,
    aimed: Option<L::Slot>,
) -> u32 {
    if let Some(target) = aimed {
        crate::interpret::amount_aimed(s, t, maker, you, amount, target)
    } else {
        crate::interpret::amount_for(s, t, maker, you, amount)
    }
    .unwrap_or(u32::MAX)
}

/// Whether `target` is one that `filter` of the permanent in `maker`, controlled by `you`,
/// names. "A creature you control" is a permanent (see CR 109.2), never a card in a graveyard.
fn aims_at<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (maker, you): (L::Slot, Seat),
    filter: &Filter,
    target: L::Slot,
) -> bool {
    if names_maker(filter) {
        target == maker
    } else {
        s.object(target).on_battlefield() && filter.matches(s, t, target, you, &s.words_of(maker))
    }
}

/// Whether the object in `source` is a card that `filter` accepts in the graveyard of the player who
/// controls the permanent in `maker`, as "creature cards in your graveyard" of its text says.
fn in_graveyard<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
    maker: L::Slot,
    filter: &Filter,
) -> bool {
    let (card, you) = (s.object(source), s.controller(maker));
    card.zone() == Zone::Graveyard
        && card.owner() == Some(you)
        && filter.matches(s, t, source, you, &s.words_of(maker))
}

/// The reduction of a cost whose mana is `mana`, an X in it counted as none: the ability's own
/// reduction `own` and those static abilities make, each only of generic mana (see [CR 118.7a]:
/// "Effects that reduce a cost by an amount of generic mana affect only the generic mana
/// component of that cost."). "This effect can't reduce the mana in that cost to less than
/// one mana." limits the reduction that says it and no other. The player may choose the order
/// (see [CR 601.2f]: "If multiple cost reductions apply, the player may apply them in any
/// order."), so such a reduction comes first: it then takes the most that it can, and the others
/// may leave nothing.
///
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub(crate) fn reduction_of<N: UnsignedNumber, S: SymbolCount>(
    mana: ManaCost<N, S>,
    own: u32,
    rules: Reductions,
) -> u64 {
    // A monocolored hybrid symbol paid as {2} has generic mana to reduce too.
    let generic = crate::mana::most_generic(mana);
    let mut floored = generic.min(rules.floored.into());
    if floored > 0 {
        let others = mana.payment_symbols() - u64::from(mana.hybrid.monocolored().least_mana());
        let mana = generic.saturating_add(others);
        floored = floored.min(mana.saturating_sub(rules.min_mana.into()));
    }
    let others = u64::from(own).saturating_add(rules.less.into());
    floored + others.min(generic - floored)
}

/// `cost`, the cost of activating an ability with X known, once the `reduction` found for it is
/// taken off.
pub(crate) fn reduced(cost: ManaCost<u64>, reduction: u64) -> ManaCost<u64> {
    if cost.hybrid.has_monocolored() {
        return crate::mana::reduced_cost(cost, cost.generic, reduction, 0);
    }
    ManaCost {
        generic: cost.generic.saturating_sub(reduction),
        ..cost
    }
}

/// Whether a static ability makes `ability` of the object in `source`, which may have no mana in
/// its cost, cost `player` mana to activate: a mana ability is then never free, whatever its
/// card says. A reduction of the first of the turn alone is left out, since the others cost mana
/// all the same. Or whether one adds a sacrifice to its cost ([`super::ability_cost_part`]). One test in
/// a game whose cards make no cost higher.
#[inline]
pub(crate) fn is_raised<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
) -> bool {
    super::ability_cost_part::adds(s, t, player, source, ability)
        || t.can(Capability::ActivationTax)
            && !changed_mana(
                s,
                t,
                player,
                source,
                ability,
                ability.cost().mana,
                Begins::Later,
            )
            .is_zero()
            && reductions_in_force(s, t, player, source, ability, &[], Begins::Later).more > 0
}

/// The life that the static abilities of the permanent in `slot` add to the cost of each of its mana
/// abilities, as "Mana abilities of this land cost an additional 1 life to activate." says
/// ([`vellum_card::Governed::ManaAbilitiesCostLife`]). One test in a game whose cards make no
/// cost higher.
#[inline]
pub(crate) fn mana_life_added<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u8 {
    let of_kind = t.rules_of(RuleKind::ManaAbilitiesCostLife);
    if t.can(Capability::ActivationTax) && !of_kind.is_empty() {
        life_added(s, t, slot, of_kind)
    } else {
        0
    }
}

#[cold]
#[inline(never)]
fn life_added<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, of_kind: Rules) -> u8 {
    // A card anywhere else has mana abilities too, and none of its static ones apply to them.
    if !s.object(slot).on_battlefield() {
        return 0;
    }
    let lost = s.abilities_may_be_lost();
    let mut life = 0u8;
    for id in object_rules(s, t, slot).common(of_kind).iter() {
        if let vellum_card::Governed::ManaAbilitiesCostLife { life: more, .. } = t.rule(id).what
            && (!lost || maker_of(s, t, slot, id).is_some())
            && own_condition_holds(s, t, slot, id)
        {
            #[cfg(debug_assertions)]
            if let Some((_, ability)) = maker_of(s, t, slot, id) {
                crate::coverage::hit(ability);
            }
            life = life.saturating_add(more);
        }
    }
    life
}

/// The loyalty counters that static abilities add to the cost of each loyalty ability `player`
/// activates of the object in `source`, as "Planeswalkers' loyalty abilities you activate cost
/// an additional [+1] to activate." says ([`vellum_card::Governed::LoyaltyCosts`]). The caller
/// combines it with the printed cost into one change (see [CR 606.5]: "those costs are combined
/// into a single cost"). 0, and no search, in a game whose cards make no such change.
///
/// [CR 606.5]: https://yawgatog.com/resources/magic-rules/#R6065
#[inline]
pub fn loyalty_added<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, source: L::Slot) -> i64 {
    let of_kind = t.rules_of(RuleKind::LoyaltyCost);
    if of_kind.is_empty() {
        0
    } else {
        loyalty_in_force(s, t, player, source, of_kind)
    }
}

#[cold]
#[inline(never)]
fn loyalty_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    of_kind: Rules,
) -> i64 {
    // "Planeswalkers' loyalty abilities": no other permanent's cost changes.
    if !s.types(t, source).intersects(Types::PLANESWALKER) {
        return 0;
    }
    let lost = s.abilities_may_be_lost();
    let mut added = 0i64;
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(of_kind).iter() {
            let rule = t.rule(id);
            if let vellum_card::Governed::LoyaltyCosts(more) = rule.what
                && filter::is_for(&rule.players, player, d.controller)
                && (!lost || maker_of(s, t, maker, id).is_some())
                && own_condition_holds(s, t, maker, id)
            {
                #[cfg(debug_assertions)]
                if let Some((_, ability)) = maker_of(s, t, maker, id) {
                    crate::coverage::hit(ability);
                }
                // Each of a stack of identical tokens makes the change.
                let makers = i64::try_from(s.multiplicity(maker)).unwrap_or(i64::MAX);
                added = added.saturating_add(i64::from(more).saturating_mul(makers));
            }
        }
    }
    added
}

/// The mana in the cost of `ability` of the object in `source`, X as printed, once the
/// increases that static abilities make for `player` are added and their reductions taken off: what a mana ability's
/// price is as the mana that pays a cost is found, where the activation path's
/// [`reduction_of`] is not on the way. Power Artifact's "Enchanted artifact's activated
/// abilities cost {2} less to activate." makes "{2}, {T}: Add {C}{C}{C}." cost {1}. The
/// printed mana, and no search, in a game whose cards make no such change.
#[inline]
pub(crate) fn reduced_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
) -> ManaCost {
    changed_mana(
        s,
        t,
        player,
        source,
        ability,
        ability.cost().mana,
        Begins::Now,
    )
}

/// [`reduced_mana`] once `x` is announced as the X of the cost, which the reductions of generic
/// mana take off too (see CR 601.2f), for an activation that `begins` then.
#[inline]
pub(crate) fn reduced_mana_at<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
    x: u8,
    begins: Begins,
) -> ManaCost {
    let mana = ability.cost().mana.with_x(x.into());
    changed_mana(s, t, player, source, ability, mana, begins)
}

#[inline]
fn changed_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
    mana: ManaCost,
    begins: Begins,
) -> ManaCost {
    if (mana.generic == 0 && !t.can(Capability::ActivationTax))
        || t.rules_of(RuleKind::AbilityCost).is_empty()
    {
        return mana;
    }
    let rules = reductions_in_force(s, t, player, source, ability, &[], begins);
    let mana = rules.raised(mana);
    let less = reduction_of(mana, 0, rules);
    mana.map_generic(|n| n.saturating_sub(u8::try_from(less).unwrap_or(u8::MAX)))
}

/// The least X of the "−X" loyalty ability `entry` of a permanent that can't have loyalty counters
/// put on it: what is added to the cost (see CR 606.5), so that the total puts none there. Zero for
/// any other.
pub(crate) fn least_loyalty_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    entry: &StackEntry<L>,
) -> u64 {
    let (StackItem::Activated { .. }, Some(source)) = (entry.item, entry.object()) else {
        return 0;
    };
    let is_loyalty = (entry.ability_in(t)).is_some_and(vellum_card::Ability::is_loyalty);
    if is_loyalty
        && rule_change::permanent_cant_get_counters(s, t, source.slot, CounterKind::Loyalty)
    {
        let added = loyalty_added(s, t, player, source.slot);
        u64::try_from(added).unwrap_or(0)
    } else {
        0
    }
}
