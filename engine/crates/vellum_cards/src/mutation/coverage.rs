//! A playable witness for each mutation kind, and a report on generated coverage.

use std::collections::BTreeMap;

use vellum_card::Types;
use vellum_engine::DecisionKind;
use vellum_scenario::{Action, Pick};

use super::neighbours::Kind;
use super::{Seen, expected, killed, killed_as, mutants};
use crate::tests::fixtures;
use crate::{CARDS, derive};

fn generated_for(card: &str) -> impl Iterator<Item = &'static vellum_scenario::Scenario> {
    derive::all()
        .iter()
        .filter(move |(name, _)| *name == card)
        .flat_map(|(_, scenarios)| scenarios.iter())
}

enum Witness {
    /// Varying generated answers and positions may all expose this field, in what the oracles
    /// compare: a failed scenario or a different final snapshot.
    Generated(&'static str),
    /// This sequence reaches a field the generator does not exercise yet.
    Scripted(&'static str, &'static vellum_scenario::Scenario),
}

fn witness(kind: Kind) -> Witness {
    use Witness::{Generated, Scripted};
    match kind {
        Kind::AbilityCondition => Scripted("Trinisphere", fixtures::TRINISPHERE),
        Kind::ActivatedGeneric | Kind::PreventionSource => Generated("Circle of Protection: Red"),
        Kind::AdditionalCost => Scripted("Abhorrent Oculus", fixtures::OCULUS_SHORT_GRAVEYARD),
        Kind::Amount | Kind::CopyTargets => Generated("Fork"),
        Kind::CastingOption | Kind::CastingOptionPart => Generated("Force of Will"),
        Kind::ChoiceOptional => Generated("Elite Spellbinder"),
        Kind::ChoiceVisibility => Generated("Show and Tell"),
        Kind::EffectObjects => Generated("Damn"),
        Kind::CopyException => Scripted("Fork", fixtures::FORK),
        Kind::CostPart | Kind::ManaProduct => Generated("Forest"),
        Kind::DamageRecipients => Generated("Lightning Bolt"),
        Kind::Destination => Generated("No More Lies"),
        Kind::EffectCondition => Generated("Dark Depths"),
        Kind::TriggerPlayer => Generated("Copper Tablet"),
        Kind::EffectPlayers => Generated("Timetwister"),
        Kind::FreeCast => Scripted("Malcolm, Alluring Scoundrel", fixtures::MALCOLM),
        Kind::Keyword | Kind::TriggerFrequency => Generated("Worldgorger Dragon"),
        // A -5/-5 meets a creature large enough to survive each neighbour.
        Kind::ModifyModification => Generated("Dismember"),
        // A copy of each opening plays on past the cleanup step.
        Kind::ModifyDuration => Generated("Giant Growth"),
        Kind::May => Generated("Trinket Mage"),
        // Its counter as -1/-1 shrinks it where the card grows it.
        Kind::PlacedCounter => Generated("Ajani's Pridemate"),
        Kind::SearchFilter => Generated("Liliana's Shade"),
        Kind::SearchCast => {
            let card = crate::names::PANGLACIAL_WURM;
            Scripted(card, &crate::written_scenarios_for(card)[0])
        }
        Kind::Prevention => Scripted("Circle of Protection: Red", fixtures::RED_PREVENTION),
        Kind::PutController
        | Kind::PutLink
        | Kind::PutTapped
        | Kind::SequenceStep
        | Kind::TargetOptional
        | Kind::TriggerCondition
        | Kind::TriggerSubject => Generated("Animate Dead"),
        // A shielded artifact of the opponent's.
        Kind::Regeneration => Generated("Shatter"),
        Kind::ReplacementBody | Kind::ReplacementEvent | Kind::ReplacementRewrite => {
            Generated("Chains of Mephistopheles")
        }
        Kind::ReplacementCondition => Generated("Jace, Wielder of Mysteries"),
        Kind::RuleGoverned | Kind::RulePlayers | Kind::RuleWhen | Kind::TriggerEvent => {
            Generated("Dandân")
        }
        // Blitz's haste, seen before the end step's sacrifice.
        Kind::StaticAffected => Generated("Tenacious Underdog"),
        Kind::StaticCondition => Generated("Wild Nacatl"),
        Kind::StaticModification => Generated("Lord of Atlantis"),
        Kind::TargetFilter => Generated("Smite"),
        Kind::TextChangeDuration => Scripted("Mind Bend", fixtures::MIND_BEND),
        Kind::Unless => Generated("Mana Tithe"),
    }
}

#[test]
fn every_mutation_kind_has_a_witness() {
    let mut missing = Vec::new();
    for &kind in Kind::ALL {
        // A generated witness counts only the kills the oracles see, as the generated bar for
        // a card without hand-written scenarios does (`mutation::generated`); a scripted one
        // has its own assertions.
        let (card, scenarios, seen) = match witness(kind) {
            Witness::Generated(card) => (card, generated_for(card).collect(), Seen::ByOracles),
            Witness::Scripted(card, scenario) => (card, vec![scenario], Seen::ByVellum),
        };
        let def = CARDS.get(card).expect("the witness card has a definition");
        let expected = expected(scenarios);
        if !mutants(def)
            .into_iter()
            .filter(|m| m.kind == kind)
            .any(|m| killed_as(m.def, &expected, seen))
        {
            missing.push(format!(
                "{card}: no witness distinguished a {kind:?} neighbour"
            ));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// "Target artifact or enchantment" as an "any of". One generated play targets an enchantment
/// that is no artifact and another an artifact that is no enchantment, so a definition that
/// drops either alternative fails a different play. With nothing to target, a scenario shows
/// the spell can't be cast, which a definition whose target is optional can. Only what the
/// oracles see counts.
#[test]
fn generated_scenarios_tell_each_target_alternative_and_optionality_apart() {
    let card = crate::names::REVOKE_EXISTENCE;
    let def = CARDS.get(card).expect("the card has a definition");
    let scenarios: Vec<_> = generated_for(card).collect();
    let killers = |neighbour: &str| -> Vec<&str> {
        let mutant = mutants(def)
            .into_iter()
            .find(|m| m.neighbour == neighbour)
            .unwrap_or_else(|| panic!("no mutant {neighbour}"));
        scenarios
            .iter()
            .filter(|&&s| killed_as(mutant.def, &expected(vec![s]), Seen::ByOracles))
            .map(|s| s.name)
            .collect()
    };
    // The type of the card each play targets.
    let targeted = |name: &str| -> Option<Types> {
        let scenario = scenarios.iter().find(|s| s.name == name)?;
        scenario.actions.iter().find_map(|action| match *action {
            Action::Answer {
                kind: DecisionKind::Target,
                pick: Pick::Card { card },
                ..
            } => CARDS.get(card).map(|def| def.front().types),
            _ => None,
        })
    };
    for (neighbour, kept) in [
        ("drop filter part 1", Types::ENCHANTMENT),
        ("drop filter part 0", Types::ARTIFACT),
    ] {
        let killers = killers(neighbour);
        let other = Types::ARTIFACT.union(Types::ENCHANTMENT).minus(kept);
        assert!(
            killers.iter().any(|&name| {
                name.ends_with("with exclusive partners")
                    && targeted(name).is_some_and(|t| t.contains(kept) && !t.intersects(other))
            }),
            "no play targeting only the dropped alternative kills {neighbour}: {killers:?}"
        );
    }
    let optional = killers("optional");
    assert!(
        optional.iter().any(|name| name.contains("unavailable")),
        "{optional:?}"
    );
}

#[test]
fn trigger_event_subject_and_frequency_regressions() {
    let cases = [
        // Noncombat damage via Psionic Gift distinguishes "deals damage" from combat-only.
        ("Hypnotic Specter", Kind::TriggerEvent),
        // Playing another permanent beside a `Subject::This` enters trigger distinguishes `A(Any)`.
        ("Portable Hole", Kind::TriggerSubject),
        // Evolve triggered twice distinguishes `Leaves`, `Subject::This`, and one-shot (`next time`).
        ("Experiment One", Kind::TriggerEvent),
        ("Experiment One", Kind::TriggerSubject),
        ("Experiment One", Kind::TriggerFrequency),
        // Evolve can trigger on toughness alone. Renown must stop after the first hit.
        ("Experiment One", Kind::TriggerCondition),
        ("Topan Freeblade", Kind::TriggerCondition),
        // A counter placed on another creature must not make a Beast.
        ("Herd Baloth", Kind::TriggerSubject),
        // Follow a suspended card through the upkeep that removes its last counter.
        ("Living End", Kind::TriggerEvent),
        ("Living End", Kind::TriggerPlayer),
        ("Living End", Kind::TriggerFrequency),
        ("Living End", Kind::TriggerCondition),
        // Cycling after the draw step reaches the third draw on the controller's turn.
        ("Tamiyo, Inquisitive Student", Kind::TriggerPlayer),
        ("Tamiyo, Inquisitive Student", Kind::TriggerFrequency),
        // A return to hand leaves the battlefield without putting a creature in a graveyard.
        ("Brokers Veteran", Kind::TriggerEvent),
        ("Brokers Veteran", Kind::TriggerFrequency),
        ("Sylvok Lifestaff", Kind::TriggerEvent),
        ("Sylvok Lifestaff", Kind::TriggerSubject),
        // Blocking and being blocked are distinct, even when another attacker is blocked.
        ("Deeproot Warrior", Kind::TriggerEvent),
        ("Deeproot Warrior", Kind::TriggerSubject),
        ("Craw Giant", Kind::TriggerEvent),
        // Sacrificing the source to cast a spell must not trigger "another creature".
        ("Fleshtaker", Kind::TriggerSubject),
        ("Hidden Dragonslayer", Kind::TriggerSubject),
        ("Wingshield Agent", Kind::TriggerPlayer),
        ("Wingshield Agent", Kind::TriggerSubject),
        // The upkeep ends before the draw and belongs to just one player.
        ("Copper Tablet", Kind::TriggerEvent),
        ("Copper Tablet", Kind::TriggerPlayer),
        ("Abhorrent Oculus", Kind::TriggerPlayer),
        ("Abhorrent Oculus", Kind::TriggerFrequency),
        ("Basri, Devoted Paladin", Kind::TriggerFrequency),
    ];
    assert_no_generated_survivors(&cases);
}

#[test]
fn a_spell_cast_by_the_ignored_player_exposes_a_trigger_player_change() {
    use vellum_scenario::{P0, P1};

    for (card, ignored) in [("Contemplation", P1), ("Dragonlair Spider", P0)] {
        let def = CARDS.get(card).unwrap();
        let plays = generated_for(card).filter(|scenario| {
            let mut casters = scenario.actions.iter().filter_map(|action| match action {
                Action::Cast { player, .. } => Some(*player),
                _ => None,
            });
            casters.next() == Some(ignored) && casters.all(|player| player == ignored)
        });
        let expected = expected(plays.collect());
        let changed = mutants(def)
            .into_iter()
            .find(|m| m.kind == Kind::TriggerPlayer)
            .unwrap();
        assert!(killed_as(changed.def, &expected, Seen::ByOracles), "{card}");
    }
}

/// Asserts that the generated scenarios of each card, counting only what the oracles see, kill
/// every mutant of its kind.
fn assert_no_generated_survivors(cases: &[(&str, Kind)]) {
    for &(card, kind) in cases {
        let def = CARDS.get(card).expect("regression card has a definition");
        let expected = expected(generated_for(card).collect());
        let survivors: Vec<_> = mutants(def)
            .into_iter()
            .filter(|m| m.kind == kind && !killed_as(m.def, &expected, Seen::ByOracles))
            .map(|m| format!("{}: {}", m.node, m.neighbour))
            .collect();
        assert!(
            survivors.is_empty(),
            "{card}: surviving {kind:?} mutants in generated scenarios alone: {survivors:?}"
        );
    }
}

#[test]
fn effect_amounts_counters_and_sequence_steps_regressions() {
    let cases = [
        // Winning a clash distinguishes omitting the clash, the won-clash condition, and the may.
        ("Whirlpool Whelm", Kind::SequenceStep),
        ("Whirlpool Whelm", Kind::EffectCondition),
        ("Whirlpool Whelm", Kind::May),
        // Sacrificing another creature triggers the sacrifice ability and exposes its amounts and steps.
        ("Fleshtaker", Kind::Amount),
        ("Fleshtaker", Kind::SequenceStep),
        // Evolve with larger creatures exposes the counter amount and +1/+1 vs -1/-1 kind.
        ("Experiment One", Kind::Amount),
        ("Experiment One", Kind::PlacedCounter),
    ];
    for (card, kind) in cases {
        let def = CARDS.get(card).expect("regression card has a definition");
        let scenarios: Vec<_> = generated_for(card).collect();
        let baseline = expected(scenarios.clone());
        assert_eq!(baseline.len(), scenarios.len(), "{card} must replay");
        let matching: Vec<_> = mutants(def)
            .into_iter()
            .filter(|m| m.kind == kind)
            .collect();
        assert!(!matching.is_empty(), "{card}: expected {kind:?} mutants");
        let survivors: Vec<_> = matching
            .into_iter()
            .filter(|m| !killed_as(m.def, &baseline, Seen::ByOracles))
            .map(|m| format!("{}: {}", m.node, m.neighbour))
            .collect();
        assert!(
            survivors.is_empty(),
            "{card}: surviving {kind:?} mutants in generated scenarios alone: {survivors:?}"
        );
    }
}

/// A regeneration shield changes nothing a snapshot shows until something destroys what it
/// protects, and a shield on a creature never meets "destroy target Equipment". Each mutant here
/// survived every generated scenario until the generator played its card again from a position
/// that shows it: Day of Judgment after the regeneration ability, and Reknit on the Equipment.
/// Only scenarios from those positions kill it, in a way the oracles see.
#[test]
fn generated_scenarios_use_regeneration_shields() {
    use crate::names;
    for (card, neighbour, position) in [
        // "Regenerate this creature" shielding the creature it is attached to: nothing.
        (
            names::DRUDGE_SKELETONS,
            "Objects::AttachedTo",
            "then destroy all creatures",
        ),
        // "Regenerate target artifact" shielding the Mender itself.
        (
            names::LOXODON_MENDER,
            "Objects::This",
            "then destroy all creatures",
        ),
        (
            names::TURN_TO_DUST,
            "Regeneration::Forbidden",
            "with a regeneration shield on a filter partner",
        ),
    ] {
        let def = CARDS.get(card).expect("the card has a definition");
        let all = mutants(def);
        let mutant = (all.iter())
            .find(|m| m.neighbour == neighbour)
            .unwrap_or_else(|| {
                let names: Vec<&str> = all.iter().map(|m| m.neighbour.as_str()).collect();
                panic!("{card} has no mutant {neighbour}, only {names:?}")
            });
        let killers: Vec<&str> = generated_for(card)
            .filter(|&s| killed_as(mutant.def, &expected(vec![s]), Seen::ByOracles))
            .map(|s| s.name)
            .collect();
        assert!(
            !killers.is_empty() && killers.iter().all(|name| name.contains(position)),
            "{card}: {neighbour} should die only in scenarios {position}: {killers:?}"
        );
    }
}

#[test]
fn rule_and_modification_regressions() {
    assert_no_generated_survivors(&[
        // "Can attack as though it didn't have defender as long as you control a creature with
        // power 4 or greater": an attack from a position with one such creature added, which a
        // mutant that keeps the defender refuses.
        ("Drowsing Tyrannodon", Kind::RuleGoverned),
        // "Colorless spells you cast with mana value 7 or greater cost {1} less": a matching
        // spell cast by each player and a nonmatching one, each tapping a different number of
        // lands under a mutant that changes the players, the amount or the spells.
        ("It That Heralds the End", Kind::RulePlayers),
        ("It That Heralds the End", Kind::RuleGoverned),
        // A triggered "+N/+N until end of turn": the trigger's event, played on into the
        // opponent's upkeep, where a mutant whose bonus lasts longer still has it.
        ("Junkblade Bruiser", Kind::ModifyDuration),
        // "Attacks each combat if able" vs "can't attack alone": attacking alone forces the
        // attack whereas the mutant forbids it.
        ("Bloodrock Cyclops", Kind::RuleGoverned),
        // "Can't attack or block alone": attacking alone and facing an attack alone distinguish
        // the attack-only and block-only mutants.
        ("Mogg Flunkies", Kind::RuleGoverned),
        // "Each player can't cast more than one noncreature spell each turn": casting one
        // matching spell and asserting a second is unavailable distinguishes 0, 2 and player
        // restrictions.
        ("Deafening Silence", Kind::RuleGoverned),
        ("Deafening Silence", Kind::RulePlayers),
        // "Can't be blocked this turn" vs "blocked by at least two": attacking into two
        // untapped fliers after triggering the ability lets the mutant block with both.
        ("Kappa Cannoneer", Kind::RuleGoverned),
    ]);
}

#[test]
fn target_filter_and_optional_regressions() {
    assert_no_generated_survivors(&[
        // Single-leaf enchantment target on an enters trigger needs a non-creature enchantment.
        ("Monk Realist", Kind::TargetFilter),
        // Graveyard enchantment target needs a non-creature enchantment in the graveyard and
        // an unavailable bare position.
        ("Skull of Orm", Kind::TargetFilter),
        ("Skull of Orm", Kind::TargetOptional),
        // "Artifact or enchantment" with a non-creature partner for each branch and an
        // unavailable bare position.
        ("Disempower", Kind::TargetFilter),
        ("Disempower", Kind::TargetOptional),
    ]);
}

/// Each mutant here changes who an effect reaches, drops a choice, or narrows a shield to one
/// class of recipient, and survived every generated scenario until the generator played its
/// card from a position that shows it: a sorcery card in the graveyard for a trigger that
/// returns one ("may" answered both ways), the created Food activated, and damage to every
/// player or every creature after a shield. Only scenarios from those positions kill it, in a
/// way the oracles see, and one of them is exported to the oracles.
#[test]
fn generated_scenarios_show_recipients_and_optional_actions() {
    use crate::names;
    for (card, node, neighbour, position) in [
        // The opponent, not the controller, chooses whether to return the sorcery.
        (
            names::ANARCHIST,
            "ability 0",
            "Players::EachOpponent",
            "with a graveyard target",
        ),
        // The sorcery comes back whether or not the controller wants it.
        (
            names::ANARCHIST,
            "ability 0",
            "without the may",
            "with a graveyard target",
        ),
        // Food's 3 life goes to the opponent. Any scenario that creates and activates Food
        // exposes who gains the life, including the spare-mana contrast openings.
        (
            names::MINTSTROSITY,
            "Food Token: ability 0",
            "Players::EachOpponent",
            "create Food Token and ",
        ),
        // The shield moves from the targeted player to the opponent.
        (
            names::ALABASTER_WALL,
            "ability 0",
            "Players::EachOpponent",
            "then deal 4 damage to each player",
        ),
        // A shield on a targeted creature that covers only players.
        (
            names::ALABASTER_WALL,
            "ability 0",
            "only players",
            "then deal 2 damage to each creature",
        ),
        // A shield on a targeted player that covers only permanents.
        (
            names::ALABASTER_WALL,
            "ability 0",
            "only permanents",
            "then deal 4 damage to each player",
        ),
    ] {
        let def = CARDS.get(card).expect("the card has a definition");
        let all = mutants(def);
        let mutant = (all.iter())
            .find(|m| m.node == node && m.neighbour == neighbour)
            .unwrap_or_else(|| {
                let names: Vec<String> = all
                    .iter()
                    .map(|m| format!("{}: {}", m.node, m.neighbour))
                    .collect();
                panic!("{card} has no mutant {node}: {neighbour}, only {names:?}")
            });
        let killers: Vec<&str> = generated_for(card)
            .filter(|&s| killed_as(mutant.def, &expected(vec![s]), Seen::ByOracles))
            .map(|s| s.name)
            .collect();
        assert!(
            !killers.is_empty() && killers.iter().all(|name| name.contains(position)),
            "{card}: {neighbour} should die only in scenarios {position}: {killers:?}"
        );
        let exported = super::witnesses(def);
        assert!(
            killers.iter().any(|name| exported.contains(name)),
            "{card}: no exported scenario kills {neighbour}: {exported:?}"
        );
    }
}
/// Counts actual kills, excluding hand-written scenarios and equivalences from the score.
#[test]
#[ignore = "reports generated-scenario mutation coverage for a developer measurement"]
fn generated_mutation_coverage() {
    let mut survivors = BTreeMap::<_, usize>::new();
    let mut covered = 0;
    for &def in CARDS.cards() {
        let generated = expected(generated_for(def.name).collect());
        let mut only_generated = true;
        for mutant in mutants(def) {
            if !killed(mutant.def, &generated) {
                only_generated = false;
                *survivors.entry(mutant.kind).or_default() += 1;
            }
        }
        covered += usize::from(only_generated);
    }
    println!(
        "{covered}/{} cards with every mutant killed by generated scenarios",
        CARDS.cards().len()
    );
    println!("survivors by kind: {survivors:?}");
}

/// A permanent that leaves the battlefield can hide a tap, and a copy can
/// prevent the snapshot from counting tapped lands. Check the same public
/// observations used to select scenarios for the independent engines.
#[test]
fn generated_activations_show_the_cost_and_the_mana_spent() {
    for (card, kind, node, count) in [
        (
            "Timeless Witness",
            Kind::ActivatedGeneric,
            "ability 1, cost",
            2,
        ),
        ("Svyelunite Temple", Kind::CostPart, "ability 2, cost", 2),
        ("Cryptolith Rite", Kind::ManaProduct, "granted ability 0", 2),
        ("Zhentarim Bandit", Kind::ManaProduct, "Treasure Token", 2),
        ("Zhentarim Bandit", Kind::CostPart, "Treasure Token", 2),
    ] {
        let def = CARDS.get(card).expect("the witness card has a definition");
        let scenarios: Vec<_> = generated_for(card).collect();
        let baseline = expected(scenarios.clone());
        assert_eq!(baseline.len(), scenarios.len(), "{card} must replay");
        let mut checked = 0;
        for m in mutants(def).into_iter().filter(|m| {
            m.kind == kind
                && m.node.contains(node)
                && (kind != Kind::CostPart || m.neighbour.starts_with("drop part"))
        }) {
            assert!(
                killed_as(m.def, &baseline, Seen::ByOracles),
                "{card}: {}: {}",
                m.node,
                m.neighbour
            );
            checked += 1;
        }
        assert_eq!(checked, count, "{card}: {node}");
    }
}

/// The oracles see only the final position and whether the actions were legal.
/// Using a granted ability or casting an exiled card exposes who got permission,
/// even when the permission itself never appears in a snapshot.
#[test]
fn generated_effect_recipients_and_sequences() {
    for (card, kind, node) in [
        // A second hit must not give another renown counter.
        ("Topan Freeblade", Kind::EffectObjects, "ability 0, step 1"),
        ("Topan Freeblade", Kind::SequenceStep, "ability 0"),
        // Destroy the creature before the delayed exile can hide where it went.
        ("Dregscape Zombie", Kind::EffectObjects, "ability 0, step 2"),
        ("Dregscape Zombie", Kind::SequenceStep, "ability 0"),
        ("Blisterspit Gremlin", Kind::EffectObjects, "ability 1"),
        ("Batterskull", Kind::EffectPlayers, "ability 0, step 0"),
        ("Stoneforge Mystic", Kind::May, "ability 0"),
        ("Stoneforge Mystic", Kind::PutTapped, "ability 1, step 1"),
        ("Lion Sash", Kind::EffectCondition, "ability 0, step 1"),
        ("Lion Sash", Kind::SequenceStep, "ability 0"),
        ("Woodfall Primus", Kind::PutController, "ability 1"),
        ("Geralf's Messenger", Kind::PutController, "ability 2"),
        ("Living End", Kind::SequenceStep, "ability 0"),
        ("Living End", Kind::EffectObjects, "ability 1"),
        ("Living End", Kind::TriggerCondition, "ability 1, condition"),
        ("Army of Allah", Kind::EffectObjects, "ability 0"),
        ("Sneak Attack", Kind::EffectObjects, "ability 0, step 0"),
        (
            "Splinter Twin",
            Kind::EffectObjects,
            "granted ability 0, step 0",
        ),
        (
            "Splinter Twin",
            Kind::EffectPlayers,
            "granted ability 0, step 0",
        ),
        ("Splinter Twin", Kind::SequenceStep, "granted ability 0"),
        // The attacker hasn't completed a dungeon in this position.
        (
            "Caves of Chaos Adventurer",
            Kind::EffectObjects,
            "ability 1, step 1, otherwise",
        ),
        (
            "Caves of Chaos Adventurer",
            Kind::EffectPlayers,
            "ability 1, step 1, otherwise",
        ),
        ("Caves of Chaos Adventurer", Kind::SequenceStep, "ability 1"),
    ] {
        let def = CARDS.get(card).expect("regression card has a definition");
        let scenarios = generated_for(card).collect::<Vec<_>>();
        let baseline = expected(scenarios.clone());
        assert_eq!(baseline.len(), scenarios.len(), "{card} must replay");
        let mut checked = 0;
        for mutant in mutants(def)
            .into_iter()
            .filter(|m| m.kind == kind && m.node == node)
        {
            assert!(
                killed_as(mutant.def, &baseline, Seen::ByOracles),
                "{card}: {node}: {}",
                mutant.neighbour
            );
            checked += 1;
        }
        assert!(checked > 0, "{card}: no {kind:?} mutant at {node}");
    }
}

/// Generated scenarios kill `WhileSource` modification durations, static granted abilities,
/// static protection modifications and affected sets, and contrasting count amounts under
/// `Seen::ByOracles`.
#[test]
fn generated_scenarios_exercise_amounts_durations_and_static_modifications() {
    use Kind::{
        Amount, DamageRecipients, ModifyDuration, ModifyModification, Regeneration, StaticAffected,
    };
    for (card, kinds) in [
        ("Sower of Temptation", &[ModifyDuration][..]),
        ("Psionic Gift", &[Amount][..]),
        ("White Knight", &[StaticAffected][..]),
        ("Kraul Harpooner", &[ModifyModification][..]),
        ("Angel of Renewal", &[Amount][..]),
        ("Dromad Purebred", &[Amount][..]),
        ("Craw Giant", &[ModifyModification, ModifyDuration][..]),
        ("Endoskeleton", &[ModifyDuration][..]),
        ("Zhao Zilong, Tiger General", &[ModifyModification][..]),
        ("Damn", &[Regeneration][..]),
        ("Lightning Bolt", &[Amount, DamageRecipients][..]),
    ] {
        let def = CARDS
            .get(card)
            .expect("the regression card has a definition");
        let scenarios: Vec<_> = generated_for(card).collect();
        let baseline = expected(scenarios.clone());
        assert_eq!(baseline.len(), scenarios.len(), "{card} must replay");
        for &kind in kinds {
            let matching: Vec<_> = mutants(def)
                .into_iter()
                .filter(|m| m.kind == kind)
                .collect();
            assert!(!matching.is_empty(), "{card} has no {kind:?} mutants");
            for m in matching {
                assert!(
                    killed_as(m.def, &baseline, Seen::ByOracles),
                    "{card}: {kind:?} survived: {}: {}",
                    m.node,
                    m.neighbour
                );
            }
        }
    }
}

/// Generated scenarios kill `CostPart`, `ActivatedGeneric` and `ManaProduct` mutants under
/// `Seen::ByOracles` across `{T}, Sacrifice` abilities, zero-generic and Aura-granted
/// abilities, token activations, and multi-color or multi-term mana abilities.
#[test]
fn generated_cost_part_activated_generic_and_mana_product_regressions() {
    for (card, kind, node, expected_count) in [
        ("Strip Mine", Kind::CostPart, "ability 1, cost", 4),
        ("Tormod's Crypt", Kind::CostPart, "ability 0, cost", 4),
        (
            "Tormod's Crypt",
            Kind::ActivatedGeneric,
            "ability 0, cost",
            1,
        ),
        (
            "Psionic Gift",
            Kind::ActivatedGeneric,
            "granted ability 0, cost",
            1,
        ),
        (
            "Mintstrosity",
            Kind::ActivatedGeneric,
            "Food Token: ability 0, cost",
            2,
        ),
        (
            "Mintstrosity",
            Kind::CostPart,
            "Food Token: ability 0, cost",
            4,
        ),
        (
            "Sylvan Caryatid",
            Kind::ManaProduct,
            "ability 0, mana product",
            2,
        ),
        (
            "Skycloud Expanse",
            Kind::ManaProduct,
            "ability 0, mana product",
            2,
        ),
    ] {
        let def = CARDS.get(card).expect("the witness card has a definition");
        let scenarios: Vec<_> = generated_for(card).collect();
        let baseline = expected(scenarios.clone());
        assert_eq!(baseline.len(), scenarios.len(), "{card} must replay");
        let mut checked = 0;
        for m in mutants(def)
            .into_iter()
            .filter(|m| m.kind == kind && m.node.contains(node))
        {
            assert!(
                killed_as(m.def, &baseline, Seen::ByOracles),
                "{card}: {}: {}",
                m.node,
                m.neighbour
            );
            checked += 1;
        }
        assert_eq!(checked, expected_count, "{card}: {node}");
    }
}
/// Generated scenarios kill token mana/activation mutants (Powerstone and Mutagen tokens),
/// crew/saddle `CostPart` bounds, mentor `TargetFilter`, storm `CopyTargets`, hidden-choice
/// `ChoiceVisibility`, required-choice `ChoiceOptional`, and `SearchFilter` under
/// `Seen::ByOracles`.
#[test]
fn generated_token_mana_crew_target_choice_search_and_copy_regressions() {
    for (card, kind, node) in [
        (
            "Argothian Opportunist",
            Kind::ManaProduct,
            "Powerstone Token",
        ),
        ("Argothian Opportunist", Kind::CostPart, "Powerstone Token"),
        ("Zoo Escapees", Kind::CostPart, "Mutagen Token"),
        ("Zoo Escapees", Kind::ActivatedGeneric, "Mutagen Token"),
        ("Zoo Escapees", Kind::TargetFilter, "Mutagen Token"),
        ("Zoo Escapees", Kind::TargetOptional, "Mutagen Token"),
        ("Bomat Bazaar Barge", Kind::CostPart, "ability 1, cost"),
        ("Caustic Bronco", Kind::CostPart, "ability 1, cost"),
        ("Blade Instructor", Kind::TargetFilter, "ability 0"),
        ("Brain Freeze", Kind::CopyTargets, "ability 1"),
        ("Stoneforge Mystic", Kind::SearchFilter, "ability 0"),
        ("Stoneforge Mystic", Kind::ChoiceVisibility, "ability 1"),
        ("Elite Spellbinder", Kind::ChoiceOptional, "ability 0"),
    ] {
        let def = CARDS.get(card).expect("the witness card has a definition");
        let scenarios: Vec<_> = generated_for(card).collect();
        let baseline = expected(scenarios.clone());
        assert_eq!(baseline.len(), scenarios.len(), "{card} must replay");
        let mut checked = 0;
        for m in mutants(def)
            .into_iter()
            .filter(|m| m.kind == kind && m.node.contains(node))
        {
            assert!(
                killed_as(m.def, &baseline, Seen::ByOracles),
                "{card}: {kind:?} survived: {}: {}",
                m.node,
                m.neighbour
            );
            checked += 1;
        }
        assert!(checked > 0, "{card}: no {kind:?} mutant at {node}");
    }
}

/// Generated scenarios kill `RulePlayers`, `RuleGoverned`, `StaticAffected`, `StaticCondition`,
/// `ReplacementEvent`, `Keyword` (Devoid, Convoke, Improvise) and `FreeCast` (Suspend) mutants
/// under `Seen::ByOracles`.
#[test]
fn generated_rules_conditions_replacements_keywords_and_suspend_regressions() {
    for (card, kind, node) in [
        ("Rampaging Ferocidon", Kind::RulePlayers, "ability 0, rule"),
        ("Thought Devourer", Kind::RulePlayers, "ability 0, rule"),
        ("Thought Devourer", Kind::RuleGoverned, "ability 0, rule"),
        ("Psionic Gift", Kind::StaticAffected, "ability 1, affected"),
        (
            "Elvish Reclaimer",
            Kind::StaticCondition,
            "ability 0, condition",
        ),
        (
            "Scrapwork Mutt",
            Kind::ReplacementEvent,
            "ability 1, step 2",
        ),
        ("Living End", Kind::FreeCast, "ability 2, step 0"),
        ("Culling Drone", Kind::Keyword, "keyword"),
        ("Loxodon Restorer", Kind::Keyword, "keyword"),
        ("Barricade Breaker", Kind::Keyword, "keyword"),
    ] {
        let def = CARDS
            .get(card)
            .expect("the regression card has a definition");
        let scenarios: Vec<_> = generated_for(card).collect();
        let baseline = expected(scenarios.clone());
        assert_eq!(baseline.len(), scenarios.len(), "{card} must replay");
        let mut checked = 0;
        for m in mutants(def)
            .into_iter()
            .filter(|m| m.kind == kind && m.node == node)
        {
            assert!(
                killed_as(m.def, &baseline, Seen::ByOracles),
                "{card}: {kind:?} survived: {}: {}",
                m.node,
                m.neighbour
            );
            checked += 1;
        }
        assert!(checked > 0, "{card}: no {kind:?} mutant at {node}");
    }
}
