//! Neighbours of an ability's interface, and reinserting its changed effect.

use std::rc::Rc;

use vellum_card::{
    Ability, AbilityKind, Behavior, CardDef, Condition, Cost, Designation, Effect, Face, Filter,
    Governed, Malformed, ManaSet, Modal, Mode, ModeCount, Players, Subject, Timing, Trigger,
    TriggerEvent, Types, ZoneSet,
};
use vellum_kernel::listener::{Unmatched, listens_to};

use super::{Kind, at as at_node, continuous, costs, effects, leak, leak_slice, operands};

mod events;
use events::neighbour_event;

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
        AbilityKind::Spell => {}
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
        AbilityKind::Triggered => {
            trigger_neighbours(ability, at, valid, &mut add);
            ward_cost_neighbours(ability, at, valid, &mut add);
        }
        AbilityKind::Static | AbilityKind::Replacement | AbilityKind::ManaChange => {
            let found = at_node(at_ability, || continuous::abilities(ability));
            for (field, kind, name, changed) in found {
                if !face.is_some_and(|face| same_own_cost(ability, &changed, face)) {
                    add(field, kind, name, preserve(ability, changed));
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
    out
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
        costs::costs(cost, true, |changed| {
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

/// The numbers of pawprints one fewer and one more than `pawprints`, neither of them 0: none for
/// a modal that counts modes, which has 0.
fn one_away(pawprints: u8) -> impl Iterator<Item = u8> {
    [pawprints.saturating_sub(1), pawprints + 1]
        .into_iter()
        .filter(move |&other| pawprints != 0 && other != 0)
}

/// `ability` with one pawprint more or fewer to spend on the modes of `modal`, or to pay for one
/// of them (see CR 700.2i).
fn pawprint_neighbours(
    ability: &Ability,
    modal: &'static Modal,
    at: &str,
    valid: &Placed,
) -> Vec<(String, Kind, String, Ability)> {
    let budgets = one_away(modal.choose.budget).map(|budget| {
        let choose = ModeCount::pawprints(budget);
        let changed = ability.with_modes(leak(Modal { choose, ..*modal }));
        let name = format!("up to {budget} pawprints");
        (format!("{at}, modes"), Kind::Amount, name, changed)
    });
    let weights = modal.modes.iter().enumerate().flat_map(|(m, mode)| {
        one_away(mode.pawprints).map(move |pawprints| {
            let mut modes = modal.modes.to_vec();
            modes[m] = mode.pawprints(pawprints);
            let changed = ability.with_modes(leak(Modal {
                modes: leak_slice(modes),
                ..*modal
            }));
            let name = format!("{pawprints} pawprints");
            (format!("{at}, mode {m}"), Kind::Amount, name, changed)
        })
    });
    (budgets.chain(weights))
        .filter(|(.., changed)| valid(*changed).is_ok())
        .collect()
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
    let choosing = |choose| ability.with_modes(leak(Modal { choose, ..*modal }));
    // A mode chosen before may be chosen again.
    if modal.choose.unchosen {
        out.push((
            format!("{at}, modes"),
            Kind::TriggerFrequency,
            "any mode, chosen before or not".to_owned(),
            choosing(ModeCount {
                unchosen: false,
                ..modal.choose
            }),
        ));
    }
    out.extend(pawprint_neighbours(ability, modal, at, valid));
    if let Some(&amount) = modal.choose.up_to {
        let found = at_node(&format!("{at}, modes"), || {
            operands::amounts_matching(amount, &|changed| {
                valid(choosing(ModeCount {
                    up_to: Some(leak(changed)),
                    ..modal.choose
                }))
                .is_ok()
            })
        });
        for (name, changed) in found {
            out.push((
                format!("{at}, modes"),
                Kind::Amount,
                format!("up to {name}"),
                choosing(ModeCount {
                    up_to: Some(leak(changed)),
                    ..modal.choose
                }),
            ));
        }
    }
    if let Some(shared) = modal.shared {
        let base = *ability;
        let with_shared = move |shared: &'static Effect| {
            base.with_modes(leak(Modal {
                shared: Some(shared),
                ..*modal
            }))
        };
        let targets = modal.modes.first().map_or(&[][..], |mode| mode.targets);
        let mut effects = Vec::new();
        super::targets::targeting(targets, || {
            effects::checking(Some(instruction_check(valid, with_shared)), || {
                effects::effect_neighbours(shared, &format!("{at}, shared"), &mut effects);
            });
        });
        for (node, kind, name, changed) in effects {
            out.push((node, kind, name, with_shared(leak(changed))));
        }
    }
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
            super::targets::target_neighbours(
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

/// `ability` with `effect` in place of its own. A mana ability is built again from the mana its
/// effect adds first and the instructions after that ([`Ability::mana_then`]).
pub(super) fn with_effect(ability: &Ability, effect: Effect) -> Ability {
    if ability.kind() != AbilityKind::Mana {
        return ability.effect(leak(effect));
    }
    match effect {
        Effect::Sequence([Effect::AddMana { mana, .. }, rest @ ..]) => {
            mana_ability(ability, *ability.cost(), *mana, rest)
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
        Designation::Infinity => changed.infinity(),
        Designation::Imprint => changed.imprint(),
        Designation::Revolt => changed.revolt(),
        Designation::Landfall => changed.landfall(),
        Designation::Coven => changed.coven(),
        Designation::Domain => changed.domain(),
        Designation::Battalion if changed.trigger().is_some() => changed.battalion(),
        Designation::Heroic if changed.trigger().is_some() => changed.heroic(),
        Designation::Lieutenant => changed.lieutenant(),
        _ => changed,
    };
    if ability.least_x() > 0 && changed.cost().mana.x > 0 {
        changed = changed.x_not_zero();
    }
    if ability.refuses_copies()
        && matches!(
            changed.kind(),
            AbilityKind::Activated | AbilityKind::Triggered
        )
    {
        changed = changed.cant_be_copied();
    }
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
        AbilityKind::Mana | AbilityKind::Static | AbilityKind::ManaChange => changed,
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
        // An attack could be any creature's instead, but the attached creature is as near and
        // needs no second attacker to tell apart.
        Subject::This
            if accepts(Subject::A(Filter::Any)) == Err(Unmatched::Subject)
                || (trigger.event == TriggerEvent::Attacks && !trigger.delayed) =>
        {
            if accepts(Subject::AttachedTo).is_err() {
                return None;
            }
            Subject::AttachedTo
        }
        // From this permanent, or from an attacker of you, to every attacker.
        Subject::This | Subject::AttackingYouOrYourPlaneswalkers => Subject::A(Filter::Any),
        Subject::A(_) | Subject::AttachedTo => Subject::This,
        // A card is cycled from a hand, so it is never the permanent on the battlefield that
        // listens for "another card". Every game plays the same without "another".
        Subject::Another(_)
            if trigger.event == TriggerEvent::Cycles && ability.zones() == ZoneSet::BATTLEFIELD =>
        {
            Subject::This
        }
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
        | Duration::UntilAnotherExiledWithThis
        | Duration::WhileAffectedHas(_)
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
    for (name, changed) in
        super::targets::subject_only_flips(trigger, ability, at, fixed_subject, valid)
    {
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
    if trigger.chosen_name {
        out.push((
            "trigger chosen name",
            Kind::TriggerSubject,
            "any name".to_owned(),
            Trigger {
                chosen_name: false,
                ..*trigger
            },
        ));
    }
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
