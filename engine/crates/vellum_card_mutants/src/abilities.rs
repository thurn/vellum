//! Neighbours of an ability's interface, and reinserting its changed effect.

use std::rc::Rc;
use vellum_card::ManaGain;

use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, CardDef, Comparison, Condition, Cost, Designation,
    Effect, Face, Filter, Governed, Malformed, ManaSet, Objects, Players, Timing, Zone, ZoneSet,
};

use super::{Kind, at as at_node, continuous, costs, effects, leak, leak_slice, operands};

mod built;
mod events;
mod modes;
mod same;
mod triggers;
use built::{for_chosen_player, limit_neighbour};
use modes::mode_neighbours;
use triggers::trigger_neighbours;

/// Check an ability in its original position. The error distinguishes a required
/// keyword field from a candidate that needs a different neighbour.
pub(super) type Placed = Rc<dyn Fn(Ability) -> Result<(), Malformed>>;

/// Recheck `def` after replacing ability `i` of face `f` (a granted ability if `granted`).
pub(super) fn placed(def: &'static CardDef, f: usize, granted: bool, i: usize) -> Placed {
    Rc::new(move |changed| {
        let face = super::faces::with_ability(&def.faces[f], granted, i, changed);
        super::with_face(def, f, face).check()
    })
}

/// The check for an instruction of an ability's effect that `rebuild` puts in that ability.
fn instruction_check(
    valid: &Placed,
    rebuild: impl Fn(&'static Effect) -> Ability + 'static,
) -> effects::Valid {
    let valid = Rc::clone(valid);
    Rc::new(move |changed| valid(rebuild(leak(changed))).is_ok())
}

pub(super) fn ability_neighbours(
    ability: &Ability,
    siblings: &[Ability],
    face: Option<&Face>,
    at: &str,
    valid: &Placed,
) -> Vec<(String, Kind, String, Ability)> {
    // Rebound schedules its trigger as the spell leaves the stack. The
    // exiled card is both its source and the card it carries.
    let source = ability.is_rebound() || carries_source(ability, siblings);
    super::targets::targeting(ability.targets(), || {
        let from_hand =
            ability.kind() == AbilityKind::Activated && ability.zones() == ZoneSet::of(Zone::Hand);
        operands::carrying_source(source, || {
            operands::only_from_hand(from_hand, || {
                own_neighbours(ability, siblings, face, at, valid)
            })
        })
    })
}

/// Whether every instruction that creates `ability` as a delayed ability carries the object
/// that creates it, as decayed's attack trigger carries the attacking token: the carried
/// object is then the delayed ability's source too.
fn carries_source(ability: &Ability, siblings: &[Ability]) -> bool {
    let Some(index) = siblings.iter().position(|a| std::ptr::eq(a, ability)) else {
        return false;
    };
    let carried = std::cell::RefCell::new(Vec::new());
    for effect in siblings.iter().flat_map(Ability::data_effects) {
        effect.any(&|e| {
            if let Effect::Delay {
                ability, object, ..
            } = *e
                && ability.index() == index
            {
                carried.borrow_mut().push(object);
            }
            false
        });
    }
    let carried = carried.into_inner();
    !carried.is_empty()
        && carried
            .iter()
            .all(|&o| o == Some(vellum_card::Objects::This))
}

/// `ability` with another amount of generic mana, or another condition, in what its cost is
/// reduced by on a condition ([`Ability::costs_less_mana_if`]), or with another amount in what its
/// targets reduce it by, since no ability has both.
fn reduction_neighbours(
    ability: &Ability,
    at: &str,
    valid: &Placed,
) -> Vec<(Kind, String, Ability)> {
    let Some(&reduction) = ability.mana_reduction() else {
        return target_reduction_neighbours(ability);
    };
    let changed = |mana, condition| {
        ability.costs_less_mana_if(leak(vellum_card::ActivationReduction { mana, condition }))
    };
    let mana = reduction.mana;
    let amounts = super::costs::unsigned(mana.generic).map(|generic| {
        let mana = vellum_card::ManaCost { generic, ..mana };
        let changed = changed(mana, reduction.condition);
        (Kind::Amount, format!("generic {generic}"), changed)
    });
    let conditions = at_node(&format!("{at}, cost reduction"), || {
        operands::conditions_matching(reduction.condition, &|condition| {
            valid(changed(mana, condition)).is_ok()
        })
    });
    let conditions = (conditions.into_iter())
        .map(|(name, condition)| (Kind::AbilityCondition, name, changed(mana, condition)));
    amounts.chain(conditions).collect()
}

/// `ability` with another amount of generic mana in what its cost is reduced by for its targets
/// ([`Ability::costs_less_if_targets`], [`Ability::costs_less_if_all_targets`]).
fn target_reduction_neighbours(ability: &Ability) -> Vec<(Kind, String, Ability)> {
    let Some((generic, _)) = ability.target_reduction() else {
        return Vec::new();
    };
    (super::costs::unsigned(generic).filter(|&n| n > 0))
        .map(|n| {
            let changed = ability.with_target_reduction(n);
            (Kind::Amount, format!("generic {n}"), changed)
        })
        .collect()
}

/// [`ability_neighbours`], with the ability's targets known to the code that names them.
fn own_neighbours(
    ability: &Ability,
    siblings: &[Ability],
    face: Option<&Face>,
    at: &str,
    valid: &Placed,
) -> Vec<(String, Kind, String, Ability)> {
    let mut out = Vec::new();
    let at_ability = at;
    let mut add = |field: &str, kind, name, changed| {
        out.push((format!("{at}, {field}"), kind, name, changed));
    };
    match ability.kind() {
        AbilityKind::Spell => copyable_neighbour(ability, &mut add),
        AbilityKind::Activated | AbilityKind::Mana => {
            let generic = ability.kind() == AbilityKind::Activated;
            let found = at_node(&format!("{at}, cost"), || {
                // A mana cost change has to leave a real activation. Dropping the
                // only tap or replacing a sacrifice with a second tap cannot witness it.
                costs::costs(*ability.cost(), generic, face.is_none(), |cost| {
                    generic
                        || playable_mana(
                            &with_cost_or_product(ability, cost, ability.produces()),
                            face.is_none(),
                        )
                })
            });
            for (kind, name, cost) in found {
                add(
                    "cost",
                    kind,
                    name,
                    with_cost_or_product(ability, cost, ability.produces()),
                );
            }
            limit_neighbour(ability, &mut add);
            if ability.kind() == AbilityKind::Mana {
                let found = at_node(at_ability, || {
                    effects::mana_products(ability, siblings, face, valid)
                });
                for (name, changed) in found {
                    add("mana product", Kind::ManaProduct, name, changed);
                }
            }
        }
        AbilityKind::Triggered => {
            trigger_neighbours(ability, at, valid, &mut add);
            ward_cost_neighbours(ability, at, valid, &mut add);
            limit_neighbour(ability, &mut add);
        }
        AbilityKind::Static | AbilityKind::Replacement | AbilityKind::ManaChange => {
            let found = at_node(at_ability, || continuous::abilities(ability));
            for entry in found {
                if !face.is_some_and(|face| same_own_cost(ability, &entry.3, face)) {
                    rule_neighbour(ability, entry, valid, &mut add);
                }
            }
        }
    }
    if let Some(condition) = ability.condition() {
        let kind = match ability.kind() {
            AbilityKind::Triggered => Kind::TriggerCondition,
            AbilityKind::Replacement => Kind::ReplacementCondition,
            AbilityKind::Spell
            | AbilityKind::Activated
            | AbilityKind::Mana
            | AbilityKind::Static
            | AbilityKind::ManaChange => Kind::AbilityCondition,
        };
        let found = at_node(&format!("{at_ability}, condition"), || {
            operands::conditions_matching(*condition, &|changed| {
                valid(ability.only_if(leak(changed))).is_ok()
            })
        });
        for (name, changed) in found {
            add("condition", kind, name, ability.only_if(leak(changed)));
        }
    }
    if let Some(amount) = ability.cost_reduction() {
        let reduced = at_node(at_ability, || operands::amounts(*amount));
        for (name, changed) in reduced {
            add(
                "cost reduction",
                Kind::Amount,
                name,
                ability.costs_less_by(leak(changed)),
            );
        }
    }
    for (kind, name, changed) in reduction_neighbours(ability, at_ability, valid) {
        add("cost reduction", kind, name, changed);
    }
    super::targets::target_neighbours(
        ability.targets(),
        at,
        |targets| ability.targeting(targets),
        valid,
        &mut out,
    );
    if let Some(modal) = ability.modes() {
        mode_neighbours(ability, modal, at, valid, &mut out);
    }
    if ability.kind() == AbilityKind::Mana {
        after_mana(ability, at, valid, &mut out);
    } else if let Behavior::Data(effect) = ability.body() {
        body_neighbours(ability, effect, at, valid, &mut out);
    }
    out.retain(|(_, kind, name, changed)| !same::same_play(ability, changed, *kind, name, face));
    out
}

/// A rule change whose condition reads `Players::DefendingPlayer` must stay about this
/// creature's own attack (`CardDef::check`), so `Block(This)` is rejected; `BeBlocked(This)`
/// is the nearest valid neighbour.
fn rule_neighbour(
    ability: &Ability,
    (field, kind, mut name, changed): (&'static str, Kind, String, Ability),
    valid: &Placed,
    add: &mut impl FnMut(&'static str, Kind, String, Ability),
) {
    let mut preserved = preserve(ability, changed);
    if kind == Kind::RuleGoverned
        && valid(preserved) == Err(Malformed::DefendingPlayer)
        && let Some(rule) = preserved.rule()
        && matches!(rule.what, vellum_card::Governed::Block(Objects::This))
    {
        let be_blocked = vellum_card::RuleChange {
            what: vellum_card::Governed::BeBlocked(Objects::This),
            ..*rule
        };
        "rule governed be blocked".clone_into(&mut name);
        preserved = preserve(ability, Ability::rule_change(leak(be_blocked)));
    }
    add(field, kind, name, preserved);
}

/// A spell that can be copied, for one that says "This spell can't be copied".
fn copyable_neighbour(
    ability: &Ability,
    add: &mut impl FnMut(&'static str, Kind, String, Ability),
) {
    if ability.refuses_copies() {
        let copied = "that can be copied".to_owned();
        add("spell", Kind::EffectObjects, copied, ability.copyable());
    }
}

fn ward_cost_neighbours(
    ability: &Ability,
    at: &str,
    valid: &Placed,
    add: &mut impl FnMut(&'static str, Kind, String, Ability),
) {
    let Some(cost) = ability.ward_cost() else {
        return;
    };
    let found = at_node(&format!("{at}, cost"), || {
        costs::costs(cost, true, false, |changed| {
            valid(preserve(ability, Ability::ward(changed))).is_ok()
        })
    });
    for (kind, name, changed) in found {
        add(
            "cost",
            kind,
            name,
            preserve(ability, Ability::ward(changed)),
        );
    }
}

fn body_neighbours(
    ability: &Ability,
    effect: &'static Effect,
    at: &str,
    valid: &Placed,
    out: &mut Vec<(String, Kind, String, Ability)>,
) {
    let mut effects = Vec::new();
    let base = *ability;
    let check = instruction_check(valid, move |changed| base.effect(changed));
    effects::checking(Some(check), || {
        effects::effect_neighbours(effect, at, &mut effects);
    });
    for (node, kind, neighbour, changed) in effects {
        let node = if neighbour.starts_with("rule ") && node == at {
            format!("{at}, rule")
        } else {
            node
        };
        let kind = if ability.kind() == AbilityKind::Replacement {
            Kind::ReplacementBody
        } else {
            kind
        };
        out.push((node, kind, neighbour, ability.effect(leak(changed))));
    }
}

fn after_mana(
    ability: &Ability,
    at: &str,
    valid: &Placed,
    out: &mut Vec<(String, Kind, String, Ability)>,
) {
    // The first instruction must add the advertised mana to the controller. Later
    // instructions can name other players even when they also say "you".
    for (i, step) in ability.after_mana().iter().enumerate() {
        let mut effects = Vec::new();
        let base = *ability;
        let rest = ability.after_mana();
        let check = instruction_check(valid, move |changed| {
            let mut rest = rest.to_vec();
            rest[i] = *changed;
            mana_ability(&base, *base.cost(), base.produces(), &rest)
        });
        let at = format!("{at}, step {}", i + 1);
        effects::checking(Some(check), || {
            effects::effect_neighbours(step, &at, &mut effects);
        });
        for (node, kind, name, effect) in effects {
            let mut rest = ability.after_mana().to_vec();
            rest[i] = effect;
            let changed = mana_ability(ability, *ability.cost(), ability.produces(), &rest);
            out.push((node, kind, name, changed));
        }
    }
}

/// Check the same cost and zone constraints as a game table before a change
/// counts toward coverage. A granted ability must also work on its recipient.
pub(super) fn playable_mana(changed: &Ability, granted: bool) -> bool {
    vellum_kernel::payable::ability(changed).is_ok()
        && vellum_kernel::listener::found_where_it_works(changed)
        && (!granted || vellum_kernel::listener::read_when_granted(changed))
}

fn with_cost_or_product(ability: &Ability, cost: Cost, product: ManaSet) -> Ability {
    if ability.kind() == AbilityKind::Activated {
        if let Designation::LevelUp(level) = ability.designation() {
            return Ability::level(level, cost);
        }
        return preserve(ability, Ability::activated(cost));
    }
    mana_ability(ability, cost, product, ability.after_mana())
}

/// The mana ability `changed`, which may be activated only by a player who controls a permanent
/// `filter` accepts. [`Ability::if_you_control`] refuses an ability that makes several mana, as a
/// neighbour of one that makes one mana may, so such a neighbour has the same restriction as a
/// condition.
pub(super) fn restricted_to(changed: Ability, filter: &'static Filter) -> Ability {
    if changed.produces().amount <= 1 {
        return changed.if_you_control(filter);
    }
    let controlled = leak(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(leak_slice(vec![*filter, Filter::Whose(&Players::You)])),
    });
    changed.only_if(leak(Condition::Compare(
        Amount::Count(controlled),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))
}

pub(super) fn mana_ability(
    ability: &Ability,
    cost: Cost,
    product: ManaSet,
    rest: &[Effect],
) -> Ability {
    // A product no `ManaSet` says keeps its terms: its neighbours change the cost alone.
    let mut changed = if let Some((_, players, stopped_by)) = ability.mana_unless() {
        Ability::mana_then(cost, unless_any_pays(product, players, stopped_by))
    } else if ability.produces() == ManaSet::NONE && !rest.is_empty() {
        let mut steps = vec![Effect::Mana(ManaGain::Product {
            player: vellum_card::Players::You,
        })];
        steps.extend_from_slice(rest);
        let body = leak(Effect::Sequence(leak_slice(steps)));
        Ability::mana_of_then(cost, ability.product(), body)
    } else if ability.produces() == ManaSet::NONE {
        Ability::mana_of(cost, ability.product())
    } else if ability.is_for_chosen_player() {
        for_chosen_player(cost, product)
    } else if rest.is_empty() {
        Ability::mana(cost, product)
    } else {
        let mut steps = vec![Effect::Mana(ManaGain::Choice {
            player: vellum_card::Players::You,
            mana: product,
        })];
        steps.extend_from_slice(rest);
        Ability::mana_then(cost, leak(Effect::Sequence(leak_slice(steps))))
    };
    if let Some(filter) = ability.only_if_you_control() {
        changed = restricted_to(changed, filter);
    }
    if let Some(restriction) = ability.spend() {
        changed = changed.spent_only(restriction);
    }
    preserve(ability, changed)
}

/// "Add [mana] unless any of [players] pays [cost]", the body of an [`Ability::mana_unless`].
fn unless_any_pays(mana: ManaSet, players: vellum_card::Players, cost: Cost) -> &'static Effect {
    let effect = leak(Effect::Mana(ManaGain::Choice {
        player: vellum_card::Players::You,
        mana,
    }));
    leak(Effect::UnlessAny {
        effect,
        players,
        cost,
    })
}

/// `ability` with `effect` in place of its own. A mana ability is built again from the mana its
/// effect adds first and the instructions after that ([`Ability::mana_then`]).
pub(super) fn with_effect(ability: &Ability, effect: Effect) -> Ability {
    if ability.kind() != AbilityKind::Mana {
        return ability.effect(leak(effect));
    }
    match effect {
        Effect::Sequence([Effect::Mana(ManaGain::Choice { mana, .. }), rest @ ..]) => {
            mana_ability(ability, *ability.cost(), *mana, rest)
        }
        // "Add one mana of any color", with no one asked to pay.
        Effect::Mana(ManaGain::Choice { mana, .. }) if ability.mana_unless().is_some() => {
            preserve(ability, Ability::mana(*ability.cost(), mana))
        }
        _ => *ability,
    }
}

/// Whether `changed` always changes what `face`'s own spell costs as `ability` does. A static
/// ability that works only on the stack, as affinity does ([CR 702.41a]: "a static ability that
/// functions while the spell with affinity is on the stack"), is read for its own spell alone,
/// whose caster is its controller. So a rule for "each player" is a rule for "you" there, and a
/// filter of spells that accepts this spell is one that accepts every spell. A rule for each
/// opponent, or a filter that refuses this spell, still leaves the cost unreduced.
///
/// [CR 702.41a]: https://yawgatog.com/resources/magic-rules/#R70241a
fn same_own_cost(ability: &Ability, changed: &Ability, face: &Face) -> bool {
    let (Some(rule), Some(other)) = (ability.rule(), changed.rule()) else {
        return false;
    };
    let (
        Governed::SpellCosts {
            spells,
            change,
            nth,
        },
        Governed::SpellCosts {
            spells: other_spells,
            change: other_change,
            nth: other_nth,
        },
    ) = (rule.what, other.what)
    else {
        return false;
    };
    let same_caster = other.players == rule.players
        || (rule.players == Players::You && other.players == Players::EachPlayer);
    let same_spell = other_spells == spells
        || (spells == Filter::Any
            && matches!(other_spells, Filter::Types(types) if face.types.intersects(types)));
    ability.zones() == ZoneSet::STACK
        && change == other_change
        && nth == other_nth
        && same_caster
        && same_spell
}

/// A kind's constructor builds its derived fields again. Carry over the other fields
/// through the same builders that card definitions use.
pub(super) fn preserve(ability: &Ability, mut changed: Ability) -> Ability {
    changed = changed.in_zones(ability.zones());
    if ability.kind() == AbilityKind::Mana && ability.limit() == vellum_card::Limit::Exhaust {
        changed = changed.exhaust();
    }
    if ability.limit() == vellum_card::Limit::ThriceEachTurn {
        changed = changed.activate_three_times_each_turn();
    }
    if ability.limit() == vellum_card::Limit::TwiceEachTurn && changed.trigger().is_none() {
        changed = changed.activate_twice_each_turn();
    }
    if let Some(amount) = ability.limit_amount() {
        changed = changed.activate_no_more_times_than(amount);
    }
    changed = match ability.timing() {
        Timing::YourTurn => changed.during_your_turn(),
        Timing::YourUpkeep => changed.during_your_upkeep(),
        Timing::Sorcery => changed.as_a_sorcery(),
        Timing::AsInstant => changed.as_an_instant(),
        // Suspend's special action, the only one with this timing, has no builder of its
        // own to carry it over yet.
        Timing::Instant | Timing::AsCastable => changed,
    };
    changed = match ability.designation() {
        Designation::AtLevel(level) => changed.at_class_level(level),
        Designation::Solved => changed.solved(),
        Designation::Infinity => changed.infinity(),
        Designation::Anchor(word) => changed.anchored(word),
        Designation::Imprint => changed.imprint(),
        Designation::Revolt => changed.revolt(),
        Designation::Landfall => changed.landfall(),
        Designation::Coven => changed.coven(),
        Designation::Corrupted => changed.corrupted(),
        Designation::Domain => changed.domain(),
        Designation::Battalion if changed.trigger().is_some() => changed.battalion(),
        Designation::Heroic if changed.trigger().is_some() => changed.heroic(),
        Designation::Lieutenant => changed.lieutenant(),
        Designation::Eminence => changed.eminence(),
        _ => changed,
    };
    if ability.least_x() > 0
        && (changed.kind() == AbilityKind::Spell || changed.cost().may_refuse_zero())
    {
        changed = changed.x_not_zero();
    }
    if ability.takes_x_from_cost() && changed.kind() == AbilityKind::Activated {
        changed = changed.x_from_cost();
    }
    if ability.refuses_copies()
        && matches!(
            changed.kind(),
            AbilityKind::Activated | AbilityKind::Triggered | AbilityKind::Spell
        )
    {
        changed = changed.cant_be_copied();
    }
    if ability.is_for_opponents() && changed.kind() == AbilityKind::Activated {
        changed = changed.opponents_only();
    }
    if ability.is_for_any_player()
        && matches!(changed.kind(), AbilityKind::Activated | AbilityKind::Mana)
    {
        changed = changed.any_player();
    }
    if ability.is_for_granter() && changed.kind() == AbilityKind::Activated {
        changed = changed.only_granter();
    }
    if ability.lingers() && changed.kind() == AbilityKind::Static && changed.layer().is_some() {
        changed = changed.lingering();
    }
    if ability.shares_paragraph() {
        changed = changed.in_paragraph_before();
    }
    if ability.says_where_x() {
        changed = changed.where_x();
    }
    if ability.says_recipient_first() {
        changed = changed.recipient_first();
    }
    if !ability.targets().is_empty() {
        changed = changed.targeting(ability.targets());
    }
    if let Some(condition) = ability.condition() {
        changed = changed.only_if(condition);
    }
    if matches!(
        ability.kind(),
        AbilityKind::Spell | AbilityKind::Activated | AbilityKind::Triggered
    ) && let Some(rule) = ability.rule()
    {
        changed = changed.starting(rule);
    }
    match ability.kind() {
        AbilityKind::Mana | AbilityKind::Static => changed,
        _ => match ability.body() {
            Behavior::Data(effect) => changed.effect(effect),
            body @ Behavior::Custom(_) => changed.custom(body),
        },
    }
}
