//! Neighbours of an ability's interface, and reinserting its changed effect.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, BasicLandTypes, Behavior, Condition, Cost, Dealing, DealtTo, Designation,
    Face, Filter, ManaColor, ManaSet, Subject, Timing, Trigger, TriggerEvent, TurnStep, ZoneSet,
};
use vellum_kernel::listener::listens_to;
use vellum_kernel::table::{is_sacrificed, is_simple};

use super::{
    Kind, Neighbours, at as at_node, continuous, costs, effects, leak, leak_slice, operands,
};

pub(super) fn ability_neighbours(
    ability: &Ability,
    siblings: &[Ability],
    face: Option<&Face>,
    at: &str,
) -> Vec<(String, Kind, String, Ability)> {
    super::targets::targeting(ability.targets(), || {
        own_neighbours(ability, siblings, face, at)
    })
}

/// [`ability_neighbours`], with the ability's targets known to the code that names them.
fn own_neighbours(
    ability: &Ability,
    siblings: &[Ability],
    face: Option<&Face>,
    at: &str,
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
                costs::costs(*ability.cost(), generic)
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
                for (name, product) in products(ability, siblings, face) {
                    add(
                        "mana product",
                        Kind::ManaProduct,
                        name,
                        with_cost_or_product(ability, *ability.cost(), product),
                    );
                }
            }
        }
        AbilityKind::Triggered => {
            let trigger = ability.trigger().expect("triggered ability");
            let found = triggers(trigger, ability);
            trigger_sites(&format!("{at}, trigger"), trigger, &found);
            for (field, kind, name, trigger) in found {
                if listens_to(&trigger, ability.zones()).is_ok() {
                    add(field, kind, name, ability.with_trigger(leak(trigger)));
                }
            }
        }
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
        add(
            "condition",
            kind,
            "negated".to_owned(),
            ability.only_if(leak(Condition::Not(condition))),
        );
        let tallies = operands::tallies(*condition);
        super::record(
            &format!("{at_ability}, condition"),
            || super::what("Condition", condition),
            1 + tallies.len(),
        );
        for (name, changed) in tallies {
            add("condition", kind, name, ability.only_if(leak(changed)));
        }
    }
    for (field, kind, name, changed) in target_neighbours(ability, at_ability) {
        add(&field, kind, name, changed);
    }
    if ability.kind() != AbilityKind::Mana
        && let Behavior::Data(effect) = ability.body()
    {
        let mut effects = Vec::new();
        effects::effect_neighbours(effect, at, &mut effects);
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
    out
}

/// Neighbours of an ability's targets: a wider or narrower filter ([`super::targets::filters`]),
/// a combat role in a target's filter swapped for another, and an optional target made required
/// or the reverse.
fn target_neighbours(ability: &Ability, at: &str) -> Vec<(String, Kind, String, Ability)> {
    let mut out = Vec::new();
    let mut add = |field: &str, kind, name, changed| {
        out.push((field.to_owned(), kind, name, changed));
    };
    for (j, spec) in ability.targets().iter().enumerate() {
        let node = format!("{at}, target {j}");
        let mut flips = super::targets::only_flips(spec.filter);
        flips.extend(super::targets::filters(spec, &node));
        let swaps = super::modified::target_swaps(ability, j);
        let roles = super::roles::target_role_swaps(ability, j);
        let filters = flips.len() + swaps.len() + roles.len();
        super::record(&node, || super::what("Filter", &spec.filter), filters);
        let optional = usize::from(spec.minimum == 0);
        super::record(
            &node,
            || super::what("TargetSpec", spec),
            filters + optional,
        );
        for (name, filter) in flips {
            let mut specs = ability.targets().to_vec();
            specs[j].filter = filter;
            add(
                &format!("target {j} filter"),
                Kind::TargetFilter,
                name,
                ability.targeting(leak_slice(specs)),
            );
        }
        for (name, changed) in roles.into_iter().chain(swaps) {
            add(
                &format!("target {j} filter"),
                Kind::TargetFilter,
                name,
                changed,
            );
        }
        if spec.minimum > 0 {
            continue;
        }
        let mut specs = ability.targets().to_vec();
        specs[j].optional = !spec.optional;
        add(
            &format!("target {j}"),
            Kind::TargetOptional,
            if spec.optional {
                "required"
            } else {
                "optional"
            }
            .to_owned(),
            ability.targeting(leak_slice(specs)),
        );
    }
    out
}

fn with_cost_or_product(ability: &Ability, cost: Cost, product: ManaSet) -> Ability {
    if ability.kind() == AbilityKind::Activated {
        if let Designation::LevelUp(level) = ability.designation() {
            return Ability::level(level, cost);
        }
        return preserve(ability, Ability::activated(cost));
    }
    // A product no `ManaSet` says keeps its terms: its neighbours change the cost alone.
    let mut changed = if ability.produces() == ManaSet::NONE {
        Ability::mana_of(cost, ability.product())
    } else {
        Ability::mana(cost, product)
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

fn products(ability: &Ability, siblings: &[Ability], face: Option<&Face>) -> Neighbours<ManaSet> {
    let product = ability.produces();
    if product == ManaSet::NONE {
        return Vec::new();
    }
    let native = face.map_or(0, |face| {
        BasicLandTypes::of(face.subtypes.read(&Words::NONE))
            .mana()
            .intrinsic_mana()
    });
    let other_simple = siblings
        .iter()
        .filter(|other| !std::ptr::eq(*other, ability) && is_simple(other))
        .fold(native, |colors, other| colors | other.produces().colors);
    let mut out = Vec::new();
    if let Some(from) = ManaColor::ALL
        .into_iter()
        .find(|&color| product.includes(color))
        && let Some(to) = ManaColor::ALL.into_iter().find(|&color| {
            let bit = ManaSet::one(color).colors;
            (bit & product.colors) == 0 && (!is_simple(ability) || (bit & other_simple) == 0)
        })
    {
        let colors = (product.colors & !ManaSet::one(from).colors) | ManaSet::one(to).colors;
        out.push((format!("{from:?} to {to:?}"), ManaSet { colors, ..product }));
    }
    // The builder represents one to three. The payment engine also requires any
    // source that makes several mana to make just one unrestricted kind.
    if product.colors.is_power_of_two()
        && ability.spend().is_none()
        && (!is_simple(ability) || other_simple == 0)
        && (is_simple(ability) || is_sacrificed(ability) || ability.timing() == Timing::AsInstant)
    {
        for amount in costs::unsigned(product.amount).filter(|n| (1..=3).contains(n)) {
            out.push((format!("amount {amount}"), ManaSet { amount, ..product }));
        }
    }
    out
}

fn trigger_subject(trigger: &Trigger, ability: &Ability) -> Subject {
    match trigger.subject {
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
        // From this permanent, or from an attacker of you, to every attacker.
        Subject::This | Subject::AttackingYouOrYourPlaneswalkers => Subject::A(Filter::Any),
        Subject::A(_) | Subject::AttachedTo => Subject::This,
        Subject::Another(filter) => Subject::A(filter),
        // Without "this creature or", it no longer triggers on itself if it fails the filter.
        Subject::ThisOr(filter) => Subject::Another(filter),
        Subject::Carried(_) => trigger.subject,
    }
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
                "attackers declared",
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

/// The neighbouring event of a trigger's, or `None` for an event that has none.
fn neighbour_event(trigger: &Trigger) -> Option<TriggerEvent> {
    use TriggerEvent as Event;
    // Choose an event with the same kind of subject, and prefer adjacent timing for
    // step triggers. The engine matcher rejects combinations it would never read.
    Some(match trigger.event {
        Event::Enters | Event::Dies => Event::Leaves,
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
        // Cycling discards the card: any discard, cycling or not.
        Event::Casts | Event::Cycles => Event::Discards,
        // One trigger for the batch, or one for each creature of it; any damage to a player,
        // or combat damage only; damage to a creature, or to a player.
        Event::DealsDamage {
            to: DealtTo::PlayerOrPlaneswalker | DealtTo::Permanent(_),
            ..
        }
        | Event::DealsDamage {
            dealing: Dealing::Any | Dealing::Noncombat,
            to: DealtTo::Player,
        }
        | Event::CombatDamageBatch => Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.event,
        // Only combat or noncombat damage, or any.
        Event::DealsDamage {
            dealing: Dealing::Combat | Dealing::Noncombat,
            to: DealtTo::Anything,
        } => Trigger::DEALS_DAMAGE.event,
        // A spell only, or a spell or an ability.
        Event::BecomesTargetOfSpellOrAbility => Event::BecomesTargetOfSpell,
        Event::BecomesTargetOfSpell
        | Event::DealsDamage { .. }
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
        // What makes a reflexive ability trigger is the condition of the instruction that
        // names it, whose neighbours negate it. Miracle's ability is linked to the reveal of
        // its own card as it is drawn: no other event makes it trigger. A room's ability
        // triggers as the venture marker moves into its room, and no other room's event is
        // one this room could have. Only removing a counter of its kind empties it.
        Event::Reflexive
        | Event::Exploits
        | Event::Miracle
        | Event::Room(_)
        | Event::DiesOrExiled
        | Event::LastCounterRemoved(_) => return None,
    })
}

/// Records the sites of a trigger whose neighbours are `found`: its event, its subject, and the
/// filter its subject names.
fn trigger_sites(node: &str, trigger: &Trigger, found: &[(&'static str, Kind, String, Trigger)]) {
    let count = |field| found.iter().filter(|&&(f, ..)| f == field).count();
    super::record(
        node,
        || super::what("TriggerEvent", &trigger.event),
        count("trigger event"),
    );
    super::record(
        node,
        || super::what("Subject", &trigger.subject),
        count("trigger subject"),
    );
    if let Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) = trigger.subject
    {
        let flips = super::targets::subject_only_flips(trigger).len();
        super::record(node, || super::what("Filter", &filter), flips);
    }
    if let TriggerEvent::State(condition) = trigger.event {
        super::record(
            node,
            || super::what("Condition", condition),
            count("trigger event"),
        );
    }
}

fn triggers(trigger: &Trigger, ability: &Ability) -> Vec<(&'static str, Kind, String, Trigger)> {
    let Some(event) = neighbour_event(trigger) else {
        return Vec::new();
    };
    let mut out = vec![(
        "trigger event",
        Kind::TriggerEvent,
        format!("{event:?}"),
        Trigger {
            event,
            cast_number: None,
            ..*trigger
        },
    )];
    // The replicate count belongs to its own spell. The validator rejects a different
    // subject while the ability still reads that count.
    if !ability.is_replicate() {
        let subject = trigger_subject(trigger, ability);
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
    for (name, changed) in super::targets::subject_only_flips(trigger) {
        out.push(("trigger subject", Kind::TriggerSubject, name, changed));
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
    if !trigger.delayed {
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
    out
}
