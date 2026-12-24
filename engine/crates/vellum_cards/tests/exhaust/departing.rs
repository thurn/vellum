//! An ability resolves the same whether or not its source is still on the battlefield, as far
//! as it reads that source: "the effect uses the object's last known information" (CR 608.2h).
//! The engine keeps that information only for the kinds of read it knows about, and one it
//! misses gives zero or nothing without a crash.
//!
//! Each of a card's generated scenarios is replayed with Boomerang in player 1's hand. Where an
//! eligible ability is about to resolve, player 1 returns a Darksteel Citadel in one branch and
//! the ability's source in the other, so that both spend the same cards and mana, then the
//! ability resolves alone and the two positions are compared.

use vellum_card::{Ability, AbilityKind, Amount, CardDef, CounterKind, Effect, Node, Objects};
use vellum_cards::{CARDS, derive, names};
use vellum_engine::state::StackEntry;
use vellum_engine::{DecisionKind, Number as _, Step, TurnStep, Zone};
use vellum_scenario::{Action, Live, P0, P1, Permanent, Scenario, setup_source, source};

/// What an ability reads of its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    /// Its power, toughness or counters.
    Reads,
    /// Its lifelink, which the Aura Lifelink gives it before the scenario's own actions.
    Lifelink,
}

/// The abilities that correctly differ, because they change their source before they read it,
/// which only a source that is still there allows. Each must still differ.
const CHANGES_ITS_SOURCE: &[(&str, AbilityKind, Variant, &str)] = &[
    (
        "The One Ring",
        AbilityKind::Activated,
        Variant::Reads,
        "puts a burden counter on itself, then draws a card for each",
    ),
    (
        "Rust Harvester",
        AbilityKind::Activated,
        Variant::Reads,
        "puts a +1/+1 counter on itself, then deals damage equal to its power",
    ),
    (
        "Aquastrand Spider",
        AbilityKind::Triggered,
        Variant::Reads,
        "graft moves a +1/+1 counter off itself, which a permanent that has left can't give",
    ),
    (
        "Cytospawn Shambler",
        AbilityKind::Triggered,
        Variant::Reads,
        "graft moves a +1/+1 counter off itself, which a permanent that has left can't give",
    ),
    (
        "Rottenmouth Viper",
        AbilityKind::Triggered,
        Variant::Reads,
        "puts a blight counter on itself, then costs each opponent life for each one on it",
    ),
];

/// What the branches of one card's abilities found.
#[derive(Default)]
struct Report {
    failures: Vec<String>,
    /// The pairs of branches compared.
    compared: Vec<(Variant, AbilityKind)>,
}

/// What is wrong with the abilities of `def` that read their source, played from its generated
/// `scenarios`.
pub(super) fn failures(def: &'static CardDef, scenarios: &[Scenario]) -> Vec<String> {
    let report = compare(def, scenarios);
    if !report.compared.is_empty() {
        println!(
            "departing: {}: {} pairs compared",
            def.name,
            report.compared.len()
        );
    }
    report.failures
}

fn abilities(def: &'static CardDef) -> impl Iterator<Item = &'static Ability> {
    def.faces.iter().flat_map(|face| face.abilities.iter())
}

fn reads_source(ability: &Ability) -> bool {
    let mut reads = false;
    ability.walk(&mut |node| {
        reads |= matches!(
            node,
            Node::Amount(
                Amount::Power(Objects::This)
                    | Amount::Toughness(Objects::This)
                    | Amount::Counters(Objects::This, _)
                    | Amount::AllCounters(Objects::This)
            )
        );
    });
    reads
}

/// The first kind of counter `def`'s abilities read on their source.
fn counter_read(def: &'static CardDef) -> Option<CounterKind> {
    let mut first = None;
    for ability in abilities(def) {
        ability.walk(&mut |node| {
            if let Node::Amount(&Amount::Counters(Objects::This, kind)) = node {
                first = first.or(Some(kind));
            }
        });
    }
    first
}

fn deals_damage(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::DealDamage { .. } | Effect::DealDamageFrom { .. }
            )
        })
    })
}

fn takes(def: &CardDef, ability: &Ability, variant: Variant) -> bool {
    matches!(
        ability.kind(),
        AbilityKind::Activated | AbilityKind::Triggered
    ) && match variant {
        Variant::Reads => reads_source(ability),
        Variant::Lifelink => {
            def.front().types.contains(vellum_card::Types::CREATURE) && deals_damage(ability)
        }
    }
}

/// `scenario` with what the two branches need, or `None` if it can't take `variant`.
fn prepare(def: &'static CardDef, scenario: &Scenario, variant: Variant) -> Option<Scenario> {
    let mut scenario = *scenario;
    let mut mine = scenario.setup.players[0].permanents.to_vec();
    if let Some(kind) = counter_read(def) {
        for p in &mut mine {
            if p.card == def.name && p.counters.is_none() {
                *p = p.counters(kind, 2);
            }
        }
    }
    if variant == Variant::Lifelink {
        let setup = &scenario.setup;
        if setup.step != TurnStep::PrecombatMain
            || setup.active != P0
            || !mine.iter().any(|p| p.card == def.name)
        {
            return None;
        }
        mine.push(Permanent::new(names::PLAINS));
        let mut hand = setup.players[0].hand.to_vec();
        hand.push(names::LIFELINK);
        scenario.setup.players[0].hand = hand.leak();
        let mut actions = vec![
            Action::cast(P0, names::LIFELINK),
            Action::choose(P0, DecisionKind::Target, def.name),
            Action::Resolve,
        ];
        actions.extend_from_slice(scenario.actions);
        scenario.actions = actions.leak();
    }
    mine.push(Permanent::new(names::DARKSTEEL_CITADEL));
    scenario.setup.players[0].permanents = mine.leak();
    let mut theirs = scenario.setup.players[1].permanents.to_vec();
    theirs.extend([Permanent::new(names::ISLAND); 2]);
    scenario.setup.players[1].permanents = theirs.leak();
    let mut hand = scenario.setup.players[1].hand.to_vec();
    hand.push(names::BOOMERANG);
    scenario.setup.players[1].hand = hand.leak();
    Some(scenario)
}

/// Runs the scripted `action`, passing for player 1 first if they hold priority, which they do
/// only because Boomerang gave them something to do.
fn scripted(live: &mut Live, action: Action) -> Result<(), String> {
    let mut result = live.act(action);
    for _ in 0..4 {
        if result.is_ok() {
            break;
        }
        match live.position(action) {
            Ok(Step::Decide(d)) if d.kind == DecisionKind::Priority && d.player == P1 => {
                live.act(Action::pass(P1))?;
                result = live.act(action);
            }
            _ => break,
        }
    }
    result
}

/// The ability of `def` on top of the stack, with its source's slot, if that source is still on
/// the battlefield and the ability does not target it.
fn about_to_resolve(live: &Live, def: &'static CardDef) -> Option<&'static Ability> {
    let state = live.state();
    let entry = state.stack().last()?;
    let ability = entry.ability_in(live.table())?;
    let source = entry.source()?;
    (abilities(def).any(|own| std::ptr::eq(own, ability))
        && state.object_ref(source.slot) == source
        && state.object(source.slot).zone() == Zone::Battlefield
        && !entry
            .targets
            .iter()
            .any(|target| target.as_object() == Some(source)))
    .then_some(ability)
}

/// What the two branches must agree on.
#[derive(Debug, PartialEq, Eq)]
struct Facts {
    life: Vec<i64>,
    libraries: Vec<usize>,
    /// Every permanent but the source, the Citadel and the Aura.
    permanents: Vec<String>,
}

/// One branch: player 1 returns `bounced` with Boomerang, then the ability on top of the stack
/// resolves alone, with the first answer to each question. `None` if the branch can't be
/// played, or if the ability is no longer on top once Boomerang has resolved.
fn branch(
    start: &Live,
    seats: u8,
    variant: Variant,
    bounced: &'static str,
    source_leaves: bool,
) -> Option<(Facts, Vec<Action>)> {
    let mut live = start.clone();
    let entry = live.state().stack().last()?;
    let (ability, source) = (entry.ability_in(live.table())?, entry.source()?);
    if let Ok(Step::Decide(d)) = live.position(Action::pass(P0))
        && d.kind == DecisionKind::Priority
        && d.player == P0
    {
        live.act(Action::pass(P0)).ok()?;
    }
    for action in [
        Action::cast(P1, names::BOOMERANG),
        Action::choose(P1, DecisionKind::Target, bounced),
        Action::Resolve,
    ] {
        live.act(action).ok()?;
    }
    let present = |live: &Live| live.state().object_ref(source.slot) == source;
    let top = live.state().stack().last()?;
    if present(&live) == source_leaves
        || top.source() != Some(source)
        || !top
            .ability_in(live.table())
            .is_some_and(|top| std::ptr::eq(top, ability))
    {
        return None;
    }
    let damage = |live: &Live| live.state().object(source.slot).damage().to_i64();
    let marked = if present(&live) { damage(&live) } else { 0 };
    live.act(Action::Resolve).ok()?;
    for _ in 0..30 {
        match live.position(Action::Resolve).ok()? {
            Step::Decide(d) if d.kind != DecisionKind::Priority => {
                let (_, answer) = *live.picks(&d).first()?;
                live.act(answer).ok()?;
            }
            Step::Decide(_) | Step::Over(_) => break,
        }
    }
    let state = live.state();
    let seats = vellum_card::Seat::ALL.iter().take(usize::from(seats));
    let mut totals: Vec<i64> = seats
        .clone()
        .map(|&p| state.player(p).life().to_i64())
        .collect();
    // Lifelink pays for damage to the source only while there is a source to damage.
    if variant == Variant::Lifelink && present(&live) {
        totals[0] -= damage(&live) - marked;
    }
    let libraries = seats.map(|&p| state.library(p).len()).collect();
    let skipped = [names::DARKSTEEL_CITADEL, names::LIFELINK];
    let mut permanents: Vec<String> = state
        .battlefield()
        .iter()
        .filter(|&&slot| slot != source.slot && !skipped.contains(&live.name(slot)))
        .map(|&slot| {
            let counters: Vec<(CounterKind, i64)> = CounterKind::ALL
                .iter()
                .map(|&kind| (kind, state.counters_of(slot, kind).to_i64()))
                .filter(|&(_, n)| n != 0)
                .collect();
            format!(
                "{} {}/{}, {} damage, {counters:?}",
                live.name(slot),
                state.power(live.table(), slot),
                state.toughness(live.table(), slot),
                state.object(slot).damage(),
            )
        })
        .collect();
    permanents.sort();
    let facts = Facts {
        life: totals,
        libraries,
        permanents,
    };
    Some((facts, live.actions().to_vec()))
}

/// A branch as a scenario to paste into a card file, for `just oracle` to play.
fn written(scenario: &Scenario, actions: &[Action]) -> String {
    let actions: Vec<String> = actions
        .iter()
        .map(|action| format!("        {},", source(action)))
        .collect();
    format!(
        "{}    .actions(&[\n{}\n    ])",
        setup_source(scenario),
        actions.join("\n")
    )
}

/// Compares each ability of `def` once for each variant it takes, in the first scenario that
/// can play both branches. A listed ability goes on to further scenarios until one differs.
fn compare(def: &'static CardDef, scenarios: &[Scenario]) -> Report {
    let mut report = Report::default();
    // A static ability that stops applying changes the game by itself.
    if derive::has_custom_body(def)
        || def.front().types.contains(vellum_card::Types::LAND)
        || abilities(def).any(|ability| ability.kind() == AbilityKind::Static)
    {
        return report;
    }
    let listed = |kind, variant| {
        CHANGES_ITS_SOURCE
            .iter()
            .any(|&(card, k, v, _)| card == def.name && k == kind && v == variant)
    };
    let mut differed = Vec::new();
    for variant in [Variant::Reads, Variant::Lifelink] {
        let wanted = abilities(def)
            .filter(|ability| takes(def, ability, variant))
            .count();
        let mut done: Vec<&Ability> = Vec::new();
        for scenario in scenarios {
            if done.len() == wanted {
                break;
            }
            let Some(scenario) = prepare(def, scenario, variant) else {
                continue;
            };
            let Ok(mut live) = Live::new(&CARDS, &scenario) else {
                continue;
            };
            for &action in scenario.actions {
                // An assertion holds for the scenario's own position, not for this one.
                if matches!(action, Action::Assert { .. }) {
                    continue;
                }
                if action == Action::Resolve
                    && live.position(action).is_ok()
                    && let Some(ability) = about_to_resolve(&live, def)
                    && takes(def, ability, variant)
                    && !done.iter().any(|&d| std::ptr::eq(d, ability))
                    && let Some(source) = live.state().stack().last().and_then(StackEntry::source)
                {
                    let seats = scenario.setup.seats;
                    let own = live.name(source.slot);
                    let stay = branch(&live, seats, variant, names::DARKSTEEL_CITADEL, false);
                    let gone = branch(&live, seats, variant, own, true);
                    if let (Some((stay, stayed)), Some((gone, left))) = (stay, gone) {
                        let kind = ability.kind();
                        report.compared.push((variant, kind));
                        let differs = stay != gone;
                        if differs {
                            differed.push((kind, variant));
                        }
                        if differs && !listed(kind, variant) {
                            report.failures.push(format!(
                                "{}: \"{}\" ({variant:?}): a {kind:?} ability resolves \
                                 differently once its source has left (CR 608.2h).\n\
                                 With the source: {stay:?}\nWithout it: {gone:?}\n\
                                 With the source:\n{}\nWithout it:\n{}",
                                def.name,
                                scenario.name,
                                written(&scenario, &stayed),
                                written(&scenario, &left),
                            ));
                        }
                        if differs || !listed(kind, variant) {
                            done.push(ability);
                        }
                    }
                }
                if scripted(&mut live, action).is_err() {
                    break;
                }
            }
        }
    }
    for &(card, kind, variant, reason) in CHANGES_ITS_SOURCE {
        if card == def.name && !differed.contains(&(kind, variant)) {
            report.failures.push(format!(
                "{card}: its {kind:?} ability ({variant:?}) no longer differs once its source \
                 has left, though it {reason}. Take it off `CHANGES_ITS_SOURCE`."
            ));
        }
    }
    report
}

/// The two abilities that players saw fail are still among those compared: a change to the
/// generator or to what an ability is eligible for must not drop them without notice.
#[test]
fn the_reported_abilities_are_compared() {
    for (name, variant) in [
        ("The One Ring", Variant::Reads),
        ("Slimefoot, the Stowaway", Variant::Lifelink),
    ] {
        let def = CARDS
            .cards()
            .iter()
            .copied()
            .find(|def| def.name == name)
            .expect("an implemented card");
        let report = compare(def, derive::of_card(def));
        assert!(
            report.compared.contains(&(variant, AbilityKind::Triggered)),
            "{name}'s triggered ability is no longer compared: {:?}",
            report.compared
        );
        assert!(report.failures.is_empty(), "{}", report.failures.join("\n"));
    }
}
