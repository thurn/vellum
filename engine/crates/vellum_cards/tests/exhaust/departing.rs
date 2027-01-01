//! An ability resolves the same whether or not an object it reads is still on the battlefield:
//! "the effect uses the object's last known information" (CR 608.2h). The object is the
//! ability's source, or the permanent its trigger event was about.
//! The engine keeps that information only for the kinds of read it knows about, and one it
//! misses gives zero or nothing without a crash.
//!
//! Each of a card's generated scenarios is replayed with Boomerang in player 1's hand. Where an
//! eligible ability is about to resolve, player 1 returns a Darksteel Citadel in one branch and
//! the object it reads in the other, so that both spend the same cards and mana, then the
//! ability resolves alone and the two positions are compared.

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, ChoiceEffect, Condition, CounterEffect, CounterKind,
    DamageInstruction, Effect, Filter, GroupRoll, Modification, Node, Objects, Players, Recipients,
    phrases::PLAYERS_BEING_ATTACKED,
};
use vellum_cards::{CARDS, derive, names};
use vellum_engine::state::ObjectRef;
use vellum_engine::{DecisionKind, Layout, Number as _, Observation, Small, Step, TurnStep, Zone};
use vellum_scenario::{Action, Live, P0, P1, Permanent, Scenario, setup_source, source};

/// What an ability reads of an object that then leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    /// Its source's power, toughness or counters.
    Reads,
    /// Its source's lifelink, which the Aura Lifelink gives it before the scenario's own
    /// actions.
    Lifelink,
    /// Its source's controller or owner, or a condition about its source.
    Source,
    /// The permanent its trigger event was about, which it only reads.
    Event,
}

/// What the branches of one card's abilities found.
#[derive(Default)]
struct Report {
    failures: Vec<String>,
    /// The pairs of branches compared.
    compared: Vec<(Variant, AbilityKind)>,
}

/// What is wrong with the abilities of `def` that read an object that then leaves, played from its generated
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

/// Whether the ability puts counters on its source, as "put a burden counter on The One Ring,
/// then draw a card for each burden counter on The One Ring" does, or doubles those there. Only a
/// source that is still there gets the counters, so what the ability then reads correctly
/// differs once it has left.
fn adds_counters_to_source(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::AddCounters {
                    objects: Objects::This,
                    ..
                } | Effect::Counters(CounterEffect::DoubleCounters {
                    objects: Objects::This,
                    ..
                })
            )
        })
    })
}

/// Whether the ability on top of the stack counts the permanent in `slot` among those on the
/// battlefield, as "damage equal to the number of Dwarves you control" counts a Dwarf that
/// deals it. The count is made as the ability resolves ([CR 608.2h]), so it is correctly one
/// less once that permanent has left.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
fn counts(live: &Live, ability: &Ability, slot: <Small as Layout>::Slot) -> bool {
    let state = live.state();
    let Some(entry) = state.stack().last() else {
        return false;
    };
    let seen = Observation::new(state, entry.controller());
    let words = seen.words_of(slot);
    let mut counts = false;
    ability.walk(&mut |node| {
        if let Node::Amount(Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter,
        })) = node
        {
            counts |= seen.matches(live.table(), filter, slot, &words);
        }
    });
    counts
}

fn deals_damage(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::DealDamage { .. }
                    | Effect::Damage(
                        DamageInstruction::DealDamageFrom { .. }
                            | DamageInstruction::DealDamageSplit { .. }
                    )
            )
        })
    })
}

/// Whether the ability deals damage to its source, as "3 damage to itself" or "1 damage to each
/// creature and each player" does when the source is a creature. Only a source that is still
/// there is dealt that damage, so what its lifelink gains correctly differs once it has left,
/// even where the damage destroys it before the two positions are compared.
fn damages_source(live: &Live, ability: &Ability) -> bool {
    let state = live.state();
    let Some((entry, source)) =
        (state.stack().last()).and_then(|entry| Some((entry, entry.source()?)))
    else {
        return false;
    };
    let seen = Observation::new(state, entry.controller());
    let words = seen.words_of(source.slot);
    let hits = |to: &Recipients| match to {
        Recipients::Permanents(objects) | Recipients::Both(_, objects) => match *objects {
            Objects::This => true,
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            } => seen.matches(live.table(), &filter, source.slot, &words),
            _ => false,
        },
        _ => false,
    };
    ability.data_effects().any(|effect| {
        effect.any(&|instruction| match instruction {
            Effect::DealDamage { to, .. } => hits(to),
            Effect::Damage(DamageInstruction::DealDamageSplit { parts, .. }) => {
                parts.iter().any(|(to, _)| hits(to))
            }
            _ => false,
        })
    })
}

/// Whether another object deals damage to the ability's source, as "that creature deals damage
/// equal to its power to this creature" does. The source's lifelink gains nothing for it.
fn source_is_dealt_damage_by_another(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::Damage(DamageInstruction::DealDamageFrom {
                    to: Recipients::Permanents(Objects::This),
                    ..
                })
            )
        })
    })
}

/// Whether an instruction that `first` picks out is followed by "if you do".
fn followed_by_if_you_do(ability: &Ability, first: &dyn Fn(&Effect) -> bool) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|instruction| {
            let Effect::Sequence(steps) = instruction else {
                return false;
            };
            steps.windows(2).any(|pair| {
                pair[0].any(&|step| first(step))
                    && matches!(
                        pair[1],
                        Effect::If {
                            condition: Condition::Did,
                            ..
                        }
                    )
            })
        })
    })
}

/// Whether what the ability does next rests on having sacrificed its source, as in "sacrifice
/// this creature. If you do, this creature deals 4 damage to that creature". A source that has
/// left the battlefield can't be sacrificed ([CR 701.21a]): "A player can't sacrifice something
/// that isn't a permanent". So the rest correctly does nothing once it has left.
///
/// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
fn rests_on_sacrificing_source(ability: &Ability) -> bool {
    followed_by_if_you_do(ability, &|step| {
        matches!(step, Effect::Sacrifice(Objects::This))
    })
}

/// Whether the ability removes counters from its source and then says "if you don't", as
/// Magmasaur does. A source that has left has no counter to remove ([CR 608.2h]), so only the
/// "don't" instructions can happen, and the two branches correctly differ.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
fn rests_on_not_removing_source_counters(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|instruction| {
            let Effect::Sequence(steps) = instruction else {
                return false;
            };
            steps.windows(2).any(|pair| {
                pair[0].any(&removes_source_counters)
                    && matches!(
                        pair[1],
                        Effect::If {
                            condition: Condition::Not(&Condition::Did),
                            ..
                        }
                    )
            })
        })
    })
}

fn removes_source_counters(step: &Effect) -> bool {
    matches!(
        step,
        Effect::Counters(
            CounterEffect::RemoveCounters {
                objects: Objects::This,
                ..
            } | CounterEffect::RemoveAllCounters(Objects::This)
        )
    )
}

/// Whether the ability removes counters from its source and then asks "if you do". A source
/// that has left has no counter to remove ([CR 608.2h] gives information, not the counter), so
/// the rest correctly does nothing.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
fn rests_on_removing_source_counters(ability: &Ability) -> bool {
    followed_by_if_you_do(ability, &removes_source_counters)
}

/// Whether the ability moves its source to another zone or changes who controls it. Only a
/// source that is still on the battlefield can be moved or taken ([CR 400.7]), so these
/// correctly differ once it has left.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
fn moves_source(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|instruction| match instruction {
            Effect::Exile(Objects::This)
            | Effect::ExileLinked(Objects::This)
            | Effect::ExileUntilThisLeaves(Objects::This)
            | Effect::Sacrifice(Objects::This)
            | Effect::ReturnToHand(Objects::This)
            | Effect::PutIntoLibrary {
                objects: Objects::This,
                ..
            }
            | Effect::ShuffleInto {
                cards: Objects::This,
                ..
            }
            | Effect::ShuffleTogether {
                cards: Objects::This,
                ..
            }
            | Effect::ExchangeControl(Objects::This, _)
            | Effect::ExchangeControl(_, Objects::This) => true,
            Effect::Modify {
                objects: Objects::This,
                modifications,
                ..
            } => modifications
                .iter()
                .any(|m| matches!(m, Modification::Control | Modification::ControlBy(_))),
            _ => false,
        })
    })
}

/// Whether the ability has eminence, which asks again as it resolves whether the card is in the
/// command zone or on the battlefield, so it correctly differs once the card is in neither.
fn has_eminence(ability: &Ability) -> bool {
    let mut eminent = false;
    ability.walk(&mut |node| {
        if let Node::Condition(condition) = node {
            eminent |= *condition == Condition::EMINENT;
        }
    });
    eminent
}

/// Whether the ability reads its source's controller or owner, or asks a condition about it.
fn reads_source_itself(ability: &Ability) -> bool {
    let mut reads = false;
    ability.walk(&mut |node| {
        reads |= matches!(
            node,
            Node::Players(Players::ControllerOf(Objects::This) | Players::OwnerOf(Objects::This))
                | Node::Condition(Condition::Is(Objects::This, _))
        );
    });
    reads
}

/// Whether the ability reads what its event was about and does nothing else to it: every time it
/// names that object, it is to read it. One that also acts on the object correctly fails to once
/// the object has left.
fn only_reads_event(ability: &Ability) -> bool {
    let (mut reads, mut names) = (0, 0);
    ability.walk(&mut |node| match node {
        Node::Objects(Objects::TriggeredOn) => names += 1,
        Node::Amount(
            Amount::Power(Objects::TriggeredOn)
            | Amount::Toughness(Objects::TriggeredOn)
            | Amount::ManaValue(Objects::TriggeredOn)
            | Amount::Counters(Objects::TriggeredOn, _)
            | Amount::AllCounters(Objects::TriggeredOn),
        )
        | Node::Players(
            Players::ControllerOf(Objects::TriggeredOn) | Players::OwnerOf(Objects::TriggeredOn),
        )
        | Node::Condition(Condition::Is(Objects::TriggeredOn, _)) => reads += 1,
        _ => {}
    });
    reads > 0 && names <= reads
}

/// Whether the ability moves a counter off its source, as graft does. A source that has left has
/// none to give ([CR 122.5]): "If either of these actions isn't possible, it's not possible to
/// move a counter".
///
/// [CR 122.5]: https://yawgatog.com/resources/magic-rules/#R1225
fn moves_counters_off_source(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::Counters(CounterEffect::MoveCounter {
                    from: Objects::This,
                    ..
                })
            )
        })
    })
}

/// Whether the ability rolls a die for each player being attacked. A source that has left combat
/// attacks no one ([CR 506.4]), so where it attacked alone there is nothing to roll.
///
/// [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
fn rolls_for_each_player_attacked(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::Choice(ChoiceEffect::RollGroup(GroupRoll {
                    count: PLAYERS_BEING_ATTACKED,
                    ..
                }))
            )
        })
    })
}

/// Removing the source changes the result of an explicit battlefield check.
fn requires_source_on_battlefield(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::If {
                    condition: Condition::Is(Objects::This, Filter::InZone(Zone::Battlefield))
                        | Condition::OnBattlefield(Objects::This),
                    ..
                }
            )
        })
    })
}

fn takes(def: &CardDef, ability: &Ability, variant: Variant) -> bool {
    let correctly_differs = moves_counters_off_source(ability)
        || rolls_for_each_player_attacked(ability)
        || requires_source_on_battlefield(ability)
        || rests_on_sacrificing_source(ability)
        || rests_on_not_removing_source_counters(ability)
        || (reads_source(ability) && adds_counters_to_source(ability));
    !correctly_differs
        && matches!(
            ability.kind(),
            AbilityKind::Activated | AbilityKind::Triggered
        )
        && match variant {
            Variant::Reads => reads_source(ability),
            Variant::Lifelink => {
                def.front().types.contains(vellum_card::Types::CREATURE) && deals_damage(ability)
            }
            Variant::Source => {
                reads_source_itself(ability)
                    && !moves_source(ability)
                    && !has_eminence(ability)
                    && !rests_on_removing_source_counters(ability)
            }
            Variant::Event => only_reads_event(ability),
        }
}

/// The permanent that the ability on top of the stack reads, which one branch returns: what its
/// event was about for [`Variant::Event`], and otherwise its source. `None` if that object is
/// not another permanent that can be returned.
fn leaving(live: &Live, variant: Variant) -> Option<ObjectRef> {
    let state = live.state();
    let entry = state.stack().last()?;
    let source = entry.source()?;
    if variant != Variant::Event {
        return Some(source);
    }
    let object = entry.info()?.object?;
    (object != source
        && state.object_ref(object.slot) == object
        && state.object(object.slot).zone() == Zone::Battlefield
        && !entry
            .targets
            .iter()
            .any(|target| target.as_object() == Some(object)))
    .then_some(object)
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
    /// Every permanent but the one that leaves, the Citadel and the Aura.
    permanents: Vec<String>,
}

/// One branch: player 1 returns the object the ability reads ([`leaving`]), or `bystander`
/// where that object stays, with Boomerang, then the ability on top of the stack resolves alone,
/// with the first answer to each question. `None` if the branch can't be played, or if the
/// ability is no longer on top once Boomerang has resolved.
fn branch(
    start: &Live,
    seats: u8,
    variant: Variant,
    bystander: &'static str,
    object_leaves: bool,
) -> Option<(Facts, Vec<Action>)> {
    let mut live = start.clone();
    let entry = live.state().stack().last()?;
    let (ability, source) = (entry.ability_in(live.table())?, entry.source()?);
    let read = leaving(&live, variant)?;
    let bounced = if object_leaves {
        live.name(read.slot)
    } else {
        bystander
    };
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
    if (live.state().object_ref(read.slot) == read) == object_leaves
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
    // Lifelink pays for the damage the source deals to itself only while there is a source to
    // damage.
    if variant == Variant::Lifelink && !source_is_dealt_damage_by_another(ability) && present(&live)
    {
        totals[0] -= damage(&live) - marked;
    }
    let libraries = seats.map(|&p| state.library(p).len()).collect();
    // An Aura attached to the object goes to the graveyard when the object leaves (CR 704.5m),
    // which is unrelated to how the ability resolves.
    let before = start.state();
    let auras: Vec<_> = before
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| {
            before.object(slot).attached_to() == Some(read.slot)
                && before
                    .derived(slot)
                    .types
                    .contains(vellum_card::Types::ENCHANTMENT)
        })
        .collect();
    let skipped = [bystander, names::LIFELINK];
    let mut permanents: Vec<String> = state
        .battlefield()
        .iter()
        .filter(|&&slot| {
            slot != read.slot && !skipped.contains(&live.name(slot)) && !auras.contains(&slot)
        })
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
/// can play both branches.
fn compare(def: &'static CardDef, scenarios: &[Scenario]) -> Report {
    let mut report = Report::default();
    // A static ability that stops applying changes the game by itself.
    if derive::has_custom_body(def)
        || def.front().types.contains(vellum_card::Types::LAND)
        || abilities(def).any(|ability| ability.kind() == AbilityKind::Static)
    {
        return report;
    }
    for variant in [
        Variant::Reads,
        Variant::Lifelink,
        Variant::Source,
        Variant::Event,
    ] {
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
                    && let Some(read) = leaving(&live, variant)
                    && !counts(&live, ability, read.slot)
                    && !(variant == Variant::Lifelink && damages_source(&live, ability))
                    && !done.iter().any(|&d| std::ptr::eq(d, ability))
                {
                    let seats = scenario.setup.seats;
                    // The control returns a permanent the ability does not count: the Citadel,
                    // or for one that counts artifacts or lands, an Island of the opponent's.
                    let bystander = [names::DARKSTEEL_CITADEL, names::ISLAND]
                        .into_iter()
                        // Boomerang names a card, so none of that name may count.
                        .find(|&name| {
                            let mut named = (live.state().battlefield().iter())
                                .filter(|&&slot| live.name(slot) == name)
                                .peekable();
                            named.peek().is_some()
                                && !named.any(|&slot| counts(&live, ability, slot))
                        });
                    let both = bystander.and_then(|bystander| {
                        let stay = branch(&live, seats, variant, bystander, false)?;
                        let gone = branch(&live, seats, variant, bystander, true)?;
                        Some((stay, gone))
                    });
                    if let Some(((stay, stayed), (gone, left))) = both {
                        let kind = ability.kind();
                        report.compared.push((variant, kind));
                        if stay != gone {
                            let object = if variant == Variant::Event {
                                "the object its event was about"
                            } else {
                                "its source"
                            };
                            report.failures.push(format!(
                                "{}: \"{}\" ({variant:?}): a {kind:?} ability resolves \
                                 differently once {object} has left (CR 608.2h).\n\
                                 With it: {stay:?}\nWithout it: {gone:?}\n\
                                 With it:\n{}\nWithout it:\n{}",
                                def.name,
                                scenario.name,
                                written(&scenario, &stayed),
                                written(&scenario, &left),
                            ));
                        }
                        done.push(ability);
                    }
                }
                if scripted(&mut live, action).is_err() {
                    break;
                }
            }
        }
    }
    report
}

/// What comparing the abilities of the card named `name` found.
fn compared(name: &str) -> Report {
    let def = CARDS
        .cards()
        .iter()
        .copied()
        .find(|def| def.name == name)
        .expect("an implemented card");
    compare(def, derive::of_card(def))
}

/// The two abilities that players saw fail are still among those compared, and so are one that
/// has another creature damage its source and one whose source has an Aura: a change to the
/// generator or to what an ability is eligible for must not drop them without notice.
#[test]
fn the_reported_abilities_are_compared() {
    for (name, variant, kind) in [
        ("The One Ring", Variant::Reads, AbilityKind::Triggered),
        (
            "Slimefoot, the Stowaway",
            Variant::Lifelink,
            AbilityKind::Triggered,
        ),
        ("Vein Drinker", Variant::Lifelink, AbilityKind::Activated),
        ("Bellowing Fiend", Variant::Lifelink, AbilityKind::Triggered),
        ("Zealot il-Vec", Variant::Lifelink, AbilityKind::Triggered),
        ("Dawn of a New Age", Variant::Reads, AbilityKind::Triggered),
        (
            "Auntie Ool, Cursewretch",
            Variant::Event,
            AbilityKind::Triggered,
        ),
        (
            "Phyrexian Obliterator",
            Variant::Event,
            AbilityKind::Triggered,
        ),
        ("Erg Raiders", Variant::Source, AbilityKind::Triggered),
    ] {
        let report = compared(name);
        assert!(
            report.compared.contains(&(variant, kind)),
            "{name}'s {kind:?} ability is no longer compared: {:?}",
            report.compared
        );
        assert!(report.failures.is_empty(), "{}", report.failures.join("\n"));
    }
}

/// The two branches correctly differ, and so are not compared, for "sacrifice this creature. If
/// you do", which deals no damage once the creature has left, for "remove a counter. If you don't",
/// which can only go that way once the creature has left, for an ability that puts counters
/// on its source and then reads them, and for one whose lifelink also gains life for the damage
/// it deals to its own source. Nor are an ability that moves counters off its source, one that
/// exchanges with a source only while it is on the battlefield, and one that rolls for each player
/// that its source alone attacks. Of the abilities that read their source itself, those that
/// shuffle it away, remove its counter for an "if you do" or have eminence are not compared as
/// [`Variant::Source`].
#[test]
fn abilities_that_correctly_differ_are_not_compared() {
    for name in [
        "Flame-Kin War Scout",
        "Furnace Scamp",
        "Durkwood Tracker",
        "Caldera Pyremaw",
        "Paradox Zone",
        "Hammerfist Giant",
        "Infected Vermin",
        "Iron Mastiff",
        "Serene Master",
        "Gatewatch Beacon",
        "Magmasaur",
    ] {
        let report = compared(name);
        assert!(report.compared.is_empty(), "{name}: {:?}", report.compared);
    }
    for name in ["Cerulean Sphinx", "Ingenious Prodigy", "Edgar Markov"] {
        let report = compared(name);
        assert!(
            report.compared.iter().all(|&(v, _)| v != Variant::Source),
            "{name}: {:?}",
            report.compared
        );
    }
}
