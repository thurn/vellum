//! Neighbours of an ability's interface, and reinserting its changed effect.

use std::rc::Rc;

use vellum_card::{
    Ability, AbilityKind, Behavior, CardDef, Condition, Cost, Dealing, DealtTo, Designation,
    Effect, Face, Filter, Malformed, ManaSet, Modal, Mode, Subject, TargetSpec, Timing, Trigger,
    TriggerEvent, TurnStep, Types, ZoneSet,
};
use vellum_kernel::listener::{Unmatched, listens_to};

use super::{Kind, at as at_node, continuous, costs, effects, leak, leak_slice, operands};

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
        operands::carrying_source(source, || {
            own_neighbours(ability, siblings, face, at, valid)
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
        AbilityKind::Spell | AbilityKind::ManaChange => {}
        AbilityKind::Activated | AbilityKind::Mana => {
            let generic = ability.kind() == AbilityKind::Activated;
            let found = at_node(&format!("{at}, cost"), || {
                // A mana cost change has to leave a real activation. Dropping the
                // only tap or replacing a sacrifice with a second tap cannot witness it.
                costs::costs(*ability.cost(), generic, |cost| {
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
            if ability.kind() == AbilityKind::Mana {
                let found = at_node(at_ability, || {
                    effects::mana_products(ability, siblings, face, valid)
                });
                for (name, changed) in found {
                    add("mana product", Kind::ManaProduct, name, changed);
                }
            }
        }
        AbilityKind::Triggered => trigger_neighbours(ability, at, valid, &mut add),
        AbilityKind::Static | AbilityKind::Replacement => {
            let found = at_node(at_ability, || continuous::abilities(ability));
            for (field, kind, name, changed) in found {
                add(field, kind, name, preserve(ability, changed));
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
    target_neighbours(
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
    out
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

/// A mode numbers its targets from zero. Rebuild only that mode when checking a
/// target or instruction, leaving the other modes and their targets alone.
fn mode_neighbours(
    ability: &Ability,
    modal: &'static Modal,
    at: &str,
    valid: &Placed,
    out: &mut Vec<(String, Kind, String, Ability)>,
) {
    for (m, mode) in modal.modes.iter().enumerate() {
        let base = *ability;
        let with_mode = move |changed: Mode| {
            let mut modes = modal.modes.to_vec();
            modes[m] = changed;
            base.with_modes(leak(Modal {
                modes: leak_slice(modes),
                ..*modal
            }))
        };
        let at = format!("{at}, mode {m}");
        let mut effects = Vec::new();
        let mode = *mode;
        let check = instruction_check(valid, move |effect| with_mode(Mode { effect, ..mode }));
        super::targets::targeting(mode.targets, || {
            target_neighbours(
                mode.targets,
                &at,
                |targets| with_mode(Mode { targets, ..mode }),
                valid,
                out,
            );
            effects::checking(Some(check), || {
                effects::effect_neighbours(mode.effect, &at, &mut effects);
            });
        });
        for (node, kind, neighbour, changed) in effects {
            let effect = leak(changed);
            out.push((node, kind, neighbour, with_mode(Mode { effect, ..mode })));
        }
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

/// Change one target of an ability or mode. Check the rebuilt definition before
/// counting a neighbour for any part of a compound filter. Outside recording,
/// the final check in [`super::mutants`] already discards invalid definitions.
fn target_neighbours(
    targets: &'static [TargetSpec],
    at: &str,
    rebuild: impl Fn(&'static [TargetSpec]) -> Ability,
    valid: &Placed,
    out: &mut Vec<(String, Kind, String, Ability)>,
) {
    for (j, spec) in targets.iter().enumerate() {
        let node = format!("{at}, target {j}");
        let replace = |changed| {
            let mut specs = targets.to_vec();
            specs[j] = changed;
            rebuild(leak_slice(specs))
        };
        let flips = super::targets::filters(spec, &node, &|filter| {
            !super::recording() || valid(replace(TargetSpec { filter, ..*spec })).is_ok()
        });
        let filters = flips.len();
        super::record(&node, || super::what("Filter", &spec.filter), filters);
        for (name, filter) in flips {
            out.push((
                format!("{node} filter"),
                Kind::TargetFilter,
                name,
                replace(TargetSpec { filter, ..*spec }),
            ));
        }
        let optional = (spec.minimum == 0)
            .then(|| {
                replace(TargetSpec {
                    optional: !spec.optional,
                    ..*spec
                })
            })
            .filter(|changed| !super::recording() || valid(*changed).is_ok());
        super::record(
            &node,
            || super::what("TargetSpec", spec),
            filters + usize::from(optional.is_some()),
        );
        if let Some(changed) = optional {
            out.push((
                node,
                Kind::TargetOptional,
                if spec.optional {
                    "required"
                } else {
                    "optional"
                }
                .to_owned(),
                changed,
            ));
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

pub(super) fn mana_ability(
    ability: &Ability,
    cost: Cost,
    product: ManaSet,
    rest: &[Effect],
) -> Ability {
    // A product no `ManaSet` says keeps its terms: its neighbours change the cost alone.
    let mut changed = if ability.produces() == ManaSet::NONE {
        Ability::mana_of(cost, ability.product())
    } else if rest.is_empty() {
        Ability::mana(cost, product)
    } else {
        let mut steps = vec![Effect::AddMana {
            player: vellum_card::Players::You,
            mana: product,
        }];
        steps.extend_from_slice(rest);
        Ability::mana_then(cost, leak(Effect::Sequence(leak_slice(steps))))
    };
    if let Some(filter) = ability.only_if_you_control() {
        changed = changed.if_you_control(filter);
    }
    if let Some(restriction) = ability.spend() {
        changed = changed.spent_only(restriction);
    }
    preserve(ability, changed)
}

/// A kind's constructor builds its derived fields again. Carry over the other fields
/// through the same builders that card definitions use.
pub(super) fn preserve(ability: &Ability, mut changed: Ability) -> Ability {
    changed = changed.in_zones(ability.zones());
    if ability.kind() == AbilityKind::Mana && ability.limit() == vellum_card::Limit::Exhaust {
        changed = changed.exhaust();
    }
    changed = match ability.timing() {
        Timing::YourTurn => changed.during_your_turn(),
        Timing::Sorcery => changed.as_a_sorcery(),
        Timing::AsInstant => changed.as_an_instant(),
        // Suspend's special action, the only one with this timing, has no builder of its
        // own to carry it over yet.
        Timing::Instant | Timing::AsCastable => changed,
    };
    changed = match ability.designation() {
        Designation::AtLevel(level) => changed.at_class_level(level),
        Designation::Solved => changed.solved(),
        Designation::Imprint => changed.imprint(),
        Designation::Revolt => changed.revolt(),
        Designation::Landfall => changed.landfall(),
        Designation::Coven => changed.coven(),
        Designation::Domain => changed.domain(),
        Designation::Battalion if changed.trigger().is_some() => changed.battalion(),
        Designation::Heroic if changed.trigger().is_some() => changed.heroic(),
        _ => changed,
    };
    if ability.shares_paragraph() {
        changed = changed.in_paragraph_before();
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

fn trigger_subject(trigger: &Trigger, ability: &Ability) -> Option<Subject> {
    // A reflexive trigger, a miracle and a room fire directly without testing a subject.
    // The replicate count belongs to its own spell, so the validator rejects another subject.
    if ability.is_replicate()
        || matches!(
            trigger.event,
            TriggerEvent::Miracle | TriggerEvent::Room(_) | TriggerEvent::Reflexive
        )
    {
        return None;
    }
    let accepts = |subject| {
        listens_to(
            &Trigger {
                subject,
                ..*trigger
            },
            ability.zones(),
        )
    };
    Some(match trigger.subject {
        // Only events about no object require the placeholder but reject a creature filter.
        // A player attacking, for example, still counts the attackers matching its filter.
        Subject::A(Filter::Any)
            if accepts(Subject::A(Filter::Types(Types::CREATURE))) == Err(Unmatched::Subject) =>
        {
            return None;
        }
        // A stack-only cast trigger with a paid-cost condition gets its source's
        // costs only when that source is the spell being cast. Matching any spell
        // would give the same result, so make the mutation exclude the source.
        Subject::This
            if trigger.event.is_cast()
                && ability.zones() == ZoneSet::STACK
                && matches!(ability.condition(), Some(Condition::Paid(_))) =>
        {
            Subject::Another(Filter::Any)
        }
        // A different creature exploiting something excludes the source even if it remains.
        Subject::This if matches!(trigger.event, TriggerEvent::Exploits) => {
            Subject::Another(Filter::Any)
        }
        // Attacks and blocks can refer to the creature the source is attached to.
        // A chapter, class level or becoming monstrous can refer only to the source.
        Subject::This if accepts(Subject::A(Filter::Any)) == Err(Unmatched::Subject) => {
            if accepts(Subject::AttachedTo).is_err() {
                return None;
            }
            Subject::AttachedTo
        }
        // From this permanent, or from an attacker of you, to every attacker.
        Subject::This | Subject::AttackingYouOrYourPlaneswalkers => Subject::A(Filter::Any),
        Subject::A(_) | Subject::AttachedTo => Subject::This,
        Subject::Another(filter) => Subject::A(filter),
        // Without "this creature or", it no longer triggers on itself if it fails the filter.
        Subject::ThisOr(filter) => Subject::Another(filter),
        Subject::Carried(_) => return None,
    })
}

/// A delayed trigger with a stated duration lasting the other common duration instead.
fn duration(trigger: &Trigger) -> Option<(&'static str, Kind, String, Trigger)> {
    use vellum_card::Duration;
    let other = match trigger.until? {
        Duration::UntilYourNextTurn | Duration::UntilYourNextEndStep => Duration::EndOfTurn,
        Duration::EndOfTurn | Duration::Indefinite => Duration::UntilYourNextTurn,
        Duration::EndOfYourNextTurn
        | Duration::WhileControlled
        | Duration::WhileAttached
        | Duration::EndOfCombat
        | Duration::WhileSource(_) => return None,
    };
    Some((
        "trigger duration",
        Kind::TriggerFrequency,
        format!("{other:?}"),
        trigger.until(other),
    ))
}

/// The counts of attackers next to a trigger's: one more, one fewer, and "exactly" for "at
/// least" or the other way round. "One or more" ([`vellum_card::Declared::ANY`]) has none, since
/// it is no count a card prints.
fn attackers_declared(trigger: &Trigger) -> Vec<(&'static str, Kind, String, Trigger)> {
    use vellum_card::Declared;
    let (declared, event): (Declared, fn(Declared) -> TriggerEvent) = match trigger.event {
        TriggerEvent::AttacksWith(declared) => (declared, TriggerEvent::AttacksWith),
        TriggerEvent::PlayerAttacks(declared) if declared != Declared::ANY => {
            (declared, TriggerEvent::PlayerAttacks)
        }
        _ => return Vec::new(),
    };
    let n = declared.number();
    let build = |n: u8, exact: bool| {
        if exact {
            Declared::exactly(n)
        } else {
            Declared::at_least(n)
        }
    };
    let exact = declared.is_exact();
    let mut counts = vec![build(n, !exact)];
    if n < 31 {
        counts.push(build(n + 1, exact));
    }
    if n > 1 {
        counts.push(build(n - 1, exact));
    }
    counts
        .into_iter()
        .map(|other| {
            (
                "trigger attackers declared",
                Kind::TriggerEvent,
                format!("{other:?}"),
                Trigger {
                    event: event(other),
                    ..*trigger
                },
            )
        })
        .collect()
}

/// Vary who was dealt the damage or whether it was combat damage.
fn damage_event(dealing: Dealing, to: DealtTo) -> TriggerEvent {
    match (dealing, to) {
        (_, DealtTo::PlayerOrPlaneswalker | DealtTo::Permanent(_))
        | (Dealing::Any | Dealing::Noncombat, DealtTo::Player) => {
            Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.event
        }
        (Dealing::Combat | Dealing::Noncombat, DealtTo::Anything) => Trigger::DEALS_DAMAGE.event,
        (Dealing::Combat, DealtTo::Player) | (Dealing::Any, DealtTo::Anything) => {
            TriggerEvent::BecomesTarget
        }
    }
}

/// The neighbouring event of a trigger's, or `None` for an event that has none.
fn neighbour_event(trigger: &Trigger) -> Option<TriggerEvent> {
    use TriggerEvent as Event;
    // Choose an event with the same kind of subject, and prefer adjacent timing for
    // step triggers. The engine matcher rejects combinations it would never read.
    Some(match trigger.event {
        Event::Enters | Event::Dies => Event::Leaves,
        // Sacrificing the source instead of exploiting a creature.
        Event::Exploits => Event::Sacrifices,
        // Without "untapped", a permanent that enters tapped triggers it too.
        Event::EntersUntapped => Event::Enters,
        // Entering too, or only transforming.
        Event::EntersOrTransformsInto => Event::Transforms,
        Event::Transforms => Event::EntersOrTransformsInto,
        // A permanent sacrificed becomes one that died however it did.
        Event::Leaves | Event::BecomesTarget | Event::Attacks | Event::Sacrifices => Event::Dies,
        // Blocking instead, attacking whether blocked or not, or attacking without another matcher.
        Event::Blocks | Event::AttacksAndIsntBlocked | Event::AttacksWithOther(_) => Event::Attacks,
        // Once per creature, or once for each opposing creature.
        Event::BecomesBlocked { by: Some(_) } | Event::BlocksOrBecomesBlocked { by: None } => {
            Event::BecomesBlocked { by: None }
        }
        Event::BecomesBlocked { by: None } => Event::BlocksOrBecomesBlocked { by: None },
        // Any damage, or combat damage only.
        Event::IsDealtDamage { to, combat } => Event::IsDealtDamage {
            to,
            combat: !combat,
        },
        Event::BlocksOrBecomesBlocked { by: Some(by) } => Event::BecomesBlocked { by: Some(by) },
        // With a count of attackers, or with any number of them.
        Event::AttacksWith(_) => Event::PlayerAttacks(vellum_card::Declared::ANY),
        // Turned sideways, or upright again.
        Event::BecomesTapped => Event::BecomesUntapped,
        Event::BecomesUntapped => Event::BecomesTapped,
        Event::Discards if trigger.batched => Event::GainsLife,
        Event::PlayerAttacks(_)
        | Event::PlaysLand
        | Event::CreatesTokens
        | Event::Discards
        | Event::CastsFrom(_)
        // Cast only, or cast or copied.
        | Event::CastsOrCopies
        // A spell that targets what is an opponent's, or any spell.
        | Event::CommitsCrime
        // The Ring tempting the player, or any spell they cast.
        | Event::RingTempts
        // An act or expend, or any spell the player casts.
        | Event::Acts(_)
        | Event::Expends(_) => Event::Casts,
        Event::Casts if matches!(trigger.subject, Subject::This) => Event::BecomesTarget,
        // A discard listener requires a filter. A card can instead watch its own
        // arrival in the graveyard from the library, or from the hand on a discard.
        Event::Cycles if matches!(trigger.subject, Subject::This) => Event::PutIntoGraveyard {
            from: Some(vellum_card::Zone::Library),
        },
        Event::Miracle => Event::PutIntoGraveyard { from: Some(vellum_card::Zone::Hand) },
        // Cycling discards the card: any discard, cycling or not.
        Event::Casts | Event::Cycles => Event::Discards,
        Event::CombatDamageBatch => Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.event,
        Event::DealsDamage { dealing, to } => damage_event(dealing, to),
        // A spell only, or a spell or an ability.
        Event::BecomesTargetOfSpellOrAbility => Event::BecomesTargetOfSpell,
        Event::BecomesTargetOfSpell
        | Event::Mutates
        | Event::BecomesMonstrous
        | Event::TurnedFaceUp => Event::BecomesTarget,
        // From one zone or from anywhere, and arriving in a graveyard or leaving it.
        Event::PutIntoGraveyard { from: Some(_) } | Event::LeavesGraveyard => {
            Event::PutIntoGraveyard { from: None }
        }
        Event::PutIntoGraveyard { from: None } => Event::PutIntoGraveyard {
            from: Some(vellum_card::Zone::Library),
        },
        // One kind of counter, or any.
        Event::CountersPut(Some(_)) => Event::CountersPut(None),
        Event::CountersPut(None) => Event::CountersPut(Some(vellum_card::CounterKind::PlusOne)),
        Event::FirstStep(step) => Event::Step(step),
        Event::Takes(vellum_card::PlayerDesignation::Monarch) => {
            Event::Takes(vellum_card::PlayerDesignation::Initiative)
        }
        Event::Takes(
            vellum_card::PlayerDesignation::Initiative
            | vellum_card::PlayerDesignation::CitysBlessing,
        ) => Event::Takes(vellum_card::PlayerDesignation::Monarch),
        Event::Step(TurnStep::Upkeep) | Event::Draws(vellum_card::Draws::Each) => {
            Event::Step(TurnStep::Draw)
        }
        Event::Draws(vellum_card::Draws::ExceptFirstInDrawStep | vellum_card::Draws::Nth(_)) => {
            Event::Draws(vellum_card::Draws::Each)
        }
        Event::Step(_) => Event::Step(TurnStep::Upkeep),
        // Another event about a player alone.
        Event::GainsLife => Event::Draws(vellum_card::Draws::Each),
        // The other way a life total changes.
        Event::LosesLife => Event::GainsLife,
        // Another event about a player and a permanent that names the player.
        Event::TappedForMana => Event::PlaysLand,
        Event::MainPhase => Event::Step(TurnStep::PrecombatMain),
        Event::ClassLevel(level) => Event::ClassLevel(if level == u8::MAX {
            level - 1
        } else {
            level + 1
        }),
        Event::Chapter { first, last } if last < u8::MAX => Event::Chapter {
            first: first + 1,
            last: last + 1,
        },
        Event::Chapter { first, last } => Event::Chapter {
            first: first.saturating_sub(1).max(1),
            last: last - 1,
        },
        Event::State(condition) => Event::State(leak(Condition::Not(condition))),
        Event::LastCounterRemoved(kind) => {
            use vellum_card::CounterKind::{PlusOne, Time};
            Event::LastCounterRemoved(if kind == Time { PlusOne } else { Time })
        }
        // At the next end step instead of immediately after the instruction.
        Event::Reflexive => Event::Step(TurnStep::End),
        Event::Room(_) | Event::DiesOrExiled => return None,
    })
}

fn trigger_neighbours(
    ability: &Ability,
    at: &str,
    valid: &Placed,
    add: &mut impl FnMut(&str, Kind, String, Ability),
) {
    let trigger = ability.trigger().expect("triggered ability");
    let (event, fixed_event) =
        super::roles::event_change(ability, trigger, neighbour_event(trigger), valid);
    if let Some((name, changed)) = event {
        add("trigger event", Kind::TriggerEvent, name, changed);
    }
    let player = super::roles::trigger_player(trigger, ability.zones());
    let subject =
        super::roles::subject_change(ability, trigger, trigger_subject(trigger, ability), valid);
    let fixed_subject = subject.is_none() && !matches!(trigger.subject, Subject::Carried(_));
    if super::recording() {
        super::roles::trigger_sites(at, ability, player, fixed_subject, fixed_event);
    }
    let mut out = Vec::new();
    if let Some(whose) = player {
        out.push((
            "trigger player",
            Kind::TriggerPlayer,
            format!("Players::{whose:?}"),
            trigger.whose(whose),
        ));
    }
    if let Some(subject) = subject {
        out.push((
            "trigger subject",
            Kind::TriggerSubject,
            format!("{subject:?}"),
            Trigger {
                subject,
                ..*trigger
            },
        ));
    }
    for (name, changed) in super::targets::subject_only_flips(trigger, ability, at, fixed_subject) {
        out.push((
            "trigger subject filter",
            Kind::TriggerSubject,
            name,
            changed,
        ));
    }
    for (name, changed) in super::targets::attacks_with_other_flips(trigger, at) {
        out.push(("trigger event filter", Kind::TriggerEvent, name, changed));
    }
    if trigger.batched {
        out.push((
            "trigger frequency",
            Kind::TriggerFrequency,
            "one per matching object".to_owned(),
            Trigger {
                batched: false,
                ..*trigger
            },
        ));
    }
    if let Some(number) = trigger.cast_number {
        use vellum_card::CastNumber;
        let other = match number {
            CastNumber::InTurn(n) => CastNumber::ByCaster(n),
            CastNumber::ByCaster(n) => CastNumber::InTurn(n),
        };
        out.push((
            "cast number",
            Kind::TriggerFrequency,
            format!("{other:?}"),
            trigger.numbered(other),
        ));
    }
    out.extend(duration(trigger));
    out.extend(attackers_declared(trigger));
    // Miracle and room abilities fire directly. They never register a listener to expire.
    if !trigger.delayed && !matches!(trigger.event, TriggerEvent::Miracle | TriggerEvent::Room(_)) {
        out.push((
            "trigger frequency",
            Kind::TriggerFrequency,
            "next time".to_owned(),
            Trigger {
                delayed: true,
                ..*trigger
            },
        ));
    }
    for (field, kind, name, changed) in out {
        if listens_to(&changed, ability.zones()).is_ok() {
            add(field, kind, name, ability.with_trigger(leak(changed)));
        }
    }
}
