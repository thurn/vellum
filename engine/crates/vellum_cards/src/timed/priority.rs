//! The run of one test: which action a player takes when they have priority, when each timed
//! check runs, and how the report is put together.

use std::fmt::Write as _;

use vellum_card::{Seat, TurnStep, Types};
use vellum_engine::{CardTable, Decision, DecisionKind, Layout, Step, ZoneKey};
use vellum_scenario::{Action, Live, Scenario, setup_source, source};

use super::answers::Answers;
use super::checks::Checked;
use super::setup::scenario;
use super::{Failed, Outcome, Record, Report, Stop, TimedAction, Verb};

/// A run of more decisions than this ends, so one test cannot stop a batch.
const MOST_DECISIONS: usize = 5000;

#[derive(Clone, Copy)]
enum What {
    Action(usize),
    Check(usize),
}

/// One action or timed check of a player, in the order of the test's source.
struct Item {
    turn: u16,
    step: TurnStep,
    what: What,
    done: bool,
    /// For a wait with a count: how many passes it has used.
    passes: usize,
    /// Whether an ability's text matched one Vellum has.
    matched: bool,
}

pub(super) struct Game<'r, L: Layout> {
    pub(super) cards: &'static CardTable,
    pub(super) record: &'r Record,
    scenario: Scenario,
    pub(super) live: Live<L>,
    /// Every action of the printed scenario, including the checks that failed.
    pub(super) script: Vec<Action>,
    pub(super) failed: Vec<Failed>,
    /// The script index of the first assertion that failed.
    pub(super) first_failure: Option<usize>,
    pub(super) answers: Answers,
    /// The engine gave up on the game.
    stalled: bool,
    queues: [Vec<Item>; 4],
}

impl<'r, L: Layout> Game<'r, L> {
    pub(super) fn deal(
        cards: &'static CardTable,
        record: &'r Record,
    ) -> Result<Game<'r, L>, String> {
        let (scenario, used) = scenario(cards, record)?;
        if record.stop.is_none() {
            return Err("the test has no stop".to_owned());
        }
        let live = Live::<L>::deal(cards, &scenario).map_err(|failure| failure.to_string())?;
        let mut queues: [Vec<(usize, u8, Item)>; 4] = Default::default();
        let item = |turn, step, what| Item {
            turn,
            step,
            what,
            done: false,
            passes: 0,
            matched: false,
        };
        for (i, a) in record.actions.iter().enumerate() {
            let entry = item(a.turn, a.step, What::Action(i));
            queues[usize::from(a.player.seat().get())].push((i, 1, entry));
        }
        for (i, check) in record.checks.iter().enumerate() {
            if let Some(at) = check.at {
                let player = check.player.ok_or("a timed check with no player")?;
                let after = check.after.unwrap_or(record.actions.len());
                let entry = item(at.turn, at.step, What::Check(i));
                queues[usize::from(player.seat().get())].push((after, 0, entry));
            }
        }
        let queues = queues.map(|mut queue| {
            queue.sort_by_key(|&(position, kind, _)| (position, kind));
            queue.into_iter().map(|(_, _, item)| item).collect()
        });
        let mut answers = Answers::new(record);
        for (seat, name) in used {
            answers.choose(seat, name);
        }
        Ok(Game {
            cards,
            record,
            scenario,
            live,
            script: Vec::new(),
            failed: Vec::new(),
            first_failure: None,
            stalled: false,
            answers,
            queues,
        })
    }

    /// Runs `action`, keeping it in the script.
    pub(super) fn act(&mut self, action: Action) -> Result<(), String> {
        self.live.act(action)?;
        self.script.push(action);
        self.answers.note_forced(self.record, &self.live);
        Ok(())
    }

    pub(super) fn finish(mut self) -> Report {
        let stopped = self.play().and_then(|()| self.final_checks());
        let mut report = Report::new(self.record.id.clone(), Outcome::Agrees, None);
        for item in self.queues.iter().flatten().filter(|item| !item.done) {
            match item.what {
                What::Action(a) if self.record.actions[a].verb != Verb::Wait => {
                    report.skipped.push(a);
                }
                What::Action(_) => {}
                // A player who can do nothing gets no priority from the engine, so a step
                // that passed without any offered them nothing.
                What::Check(c)
                    if self.record.checks[c].check == "playable"
                        && self.record.checks[c].not
                        && self.now_against(item.turn, item.step).is_gt() => {}
                What::Check(c) => report.skipped_checks.push(c),
            }
        }
        report.skipped.sort_unstable();
        report.skipped_checks.sort_unstable();
        report.unused = self.answers.unused(self.record);
        report.plans = self.answers.plans;
        report.stalled = self.stalled;
        report.failed = std::mem::take(&mut self.failed);
        let unmatched = self
            .queues
            .iter()
            .flatten()
            .find_map(|item| match item.what {
                What::Action(a) if !item.done && !item.matched => {
                    let action = &self.record.actions[a];
                    matches!(action.verb, Verb::Activate | Verb::Mana)
                        .then(|| action.ability.clone().unwrap_or_default())
                }
                _ => None,
            });
        match stopped {
            Err(stop) => {
                let (outcome, why) = stop.report();
                report.outcome = outcome;
                report.reason = Some(why);
            }
            Ok(()) if unmatched.is_some() => {
                report.outcome = Outcome::UnmatchedAbility;
                report.reason = unmatched;
            }
            Ok(()) if !report.failed.is_empty() => report.outcome = Outcome::Disagrees,
            Ok(())
                if !report.skipped.is_empty()
                    || !report.skipped_checks.is_empty()
                    || !report.unused.is_empty() =>
            {
                report.outcome = Outcome::Leftover;
            }
            Ok(()) => {}
        }
        report.source = Some(self.source());
        if matches!(report.outcome, Outcome::Agrees | Outcome::Disagrees)
            && let Some(why) = self.replay_differs()
        {
            report.outcome = Outcome::Unplayable;
            report.reason = Some(format!("the printed scenario does not replay: {why}"));
        }
        report
    }

    fn source(&self) -> String {
        let mut actions = String::new();
        for action in &self.script {
            let _ = writeln!(actions, "        {},", source(action));
        }
        format!(
            "{}    .actions(&[\n{actions}    ])\n",
            setup_source(&self.scenario)
        )
    }

    /// How `vellum_scenario::run` of the script differs from this run, if it does.
    fn replay_differs(&self) -> Option<String> {
        let actions: &'static [Action] = Box::leak(self.script.clone().into_boxed_slice());
        let replay = vellum_scenario::run(self.cards, &self.scenario.actions(actions));
        match (replay, self.first_failure) {
            (Ok(()), None) => None,
            (Err(failure), Some(at)) if failure.action == Some(at) => None,
            (Ok(()), Some(at)) => Some(format!("action {at} holds when replayed")),
            (Err(failure), _) => Some(failure.to_string()),
        }
    }

    fn play(&mut self) -> Result<(), Stop> {
        let end = (self.record.stop)
            .map(|at| (at.turn, at.step))
            .ok_or_else(|| Stop::Unplayable("the test has no stop".to_owned()))?;
        for _ in 0..MOST_DECISIONS {
            let (turn, step) = self.milestone(end);
            let position = self
                .live
                .position(Action::AdvanceTo { turn, step })
                .map_err(Stop::Unplayable)?;
            self.answers.note_forced(self.record, &self.live);
            let d = match position {
                Step::Decide(d) => d,
                Step::Over(vellum_engine::Outcome::Stalled(why)) => {
                    self.stalled = true;
                    return Err(Stop::Unplayable(format!("the engine gave up: {why:?}")));
                }
                Step::Over(_) => return Ok(()),
            };
            if d.kind == DecisionKind::Priority {
                if self.priority(&d, end)? {
                    return Ok(());
                }
            } else {
                let action = self.answers.answer(self.record, &self.live, &d)?;
                self.act(action).map_err(Stop::Unplayable)?;
            }
        }
        Err(Stop::Unplayable(format!(
            "more than {MOST_DECISIONS} decisions"
        )))
    }

    /// Whether the game is past (`Greater`), at or before a turn and step.
    fn now_against(&self, turn: u16, step: TurnStep) -> std::cmp::Ordering {
        self.live.state().compare_named_step(turn, step)
    }

    /// The next turn and step where the game must stop even if passing is all anyone can do:
    /// that of a timed check, or the test's stop.
    fn milestone(&self, end: (u16, TurnStep)) -> (u16, TurnStep) {
        (self.queues.iter().flatten())
            .filter(|item| !item.done && matches!(item.what, What::Check(_)))
            .map(|item| (item.turn, item.step))
            .filter(|&(turn, step)| !self.now_against(turn, step).is_gt())
            .chain([end])
            .min()
            .unwrap_or(end)
    }

    /// Acts for the player with priority, or passes; true when the test's stop is reached.
    fn priority(&mut self, d: &Decision<L>, end: (u16, TurnStep)) -> Result<bool, Stop> {
        // A casting is over, with any target the game never asked for.
        self.answers.end_aim();
        let now = self.live.state().turn();
        let (turn, step, active) = (now.number(), now.step(), now.active());
        // Where the engine would have passed silently, only an advance stops a replay too.
        if d.player == active && self.milestone(end) == (turn, step) {
            self.act(Action::AdvanceTo { turn, step })
                .map_err(Stop::Unplayable)?;
        }
        let against_end = self.now_against(end.0, end.1);
        if against_end.is_gt() {
            return Err(Stop::Unplayable(format!(
                "the game never stops at turn {} {:?}",
                end.0, end.1
            )));
        }
        let seat = usize::from(d.decider.get());
        if self.walk(seat, Some(d))? {
            return Ok(false);
        }
        // Another player's checks see the same game now, though they may never get priority
        // to run them: the engine passes for a player who can do nothing.
        for other in (0..self.queues.len()).filter(|&other| other != seat) {
            self.walk(other, None)?;
        }
        let waiting_elsewhere = d.decider == active
            && self.queues.iter().enumerate().any(|(other, queue)| {
                other != seat
                    && queue.iter().any(|item| {
                        !item.done
                            && matches!(item.what, What::Action(a)
                                if self.record.actions[a].verb != Verb::Wait)
                            && self.now_against(item.turn, item.step).is_eq()
                    })
            });
        // `XMage` stops when the stop step ends, so whatever is on the stack resolves first.
        if against_end.is_eq() && !waiting_elsewhere && self.live.state().stack().is_empty() {
            return Ok(true);
        }
        self.act(Action::pass(d.decider))
            .map_err(Stop::Unplayable)?;
        Ok(false)
    }

    /// Goes through `seat`'s items of this turn and step in order. With the decision `d`,
    /// which is theirs, does the first action Vellum offers and returns true. Without it, runs
    /// only the checks and waits that come before their next action.
    fn walk(&mut self, seat: usize, d: Option<&Decision<L>>) -> Result<bool, Stop> {
        for i in 0..self.queues[seat].len() {
            let item = &self.queues[seat][i];
            if item.done || !self.now_against(item.turn, item.step).is_eq() {
                continue;
            }
            match item.what {
                What::Check(c) => {
                    let check = &self.record.checks[c];
                    if d.is_none() && check.check == "playable" {
                        return Ok(false);
                    }
                    self.check(c, d)?;
                    self.queues[seat][i].done = true;
                }
                What::Action(a) => {
                    let action = &self.record.actions[a];
                    if action.verb == Verb::Wait {
                        if self.waits(seat, i, action.count, d.is_some()) {
                            return Ok(false);
                        }
                        self.queues[seat][i].done = true;
                    } else if let Some(d) = d {
                        if self.try_action(seat, i, action, d)? {
                            return Ok(true);
                        }
                    } else {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(false)
    }

    /// Whether the wait at `i` still holds: while the stack is not empty, and, with a count,
    /// until the player has passed that many times. `passing` is whether they pass now.
    fn waits(&mut self, seat: usize, i: usize, count: Option<usize>, passing: bool) -> bool {
        let empty = self.live.state().stack().is_empty();
        let item = &mut self.queues[seat][i];
        if empty || count.is_some_and(|count| item.passes >= count) {
            return false;
        }
        item.passes += usize::from(passing);
        true
    }

    fn check(&mut self, c: usize, d: Option<&Decision<L>>) -> Result<(), Stop> {
        let check = &self.record.checks[c];
        let outcome = Checked::new(self, check, d)
            .run()
            .map_err(Stop::Unplayable)?;
        if let Some(found) = outcome {
            self.failed.push(Failed {
                check: c,
                kind: check.check.clone(),
                expected: match &check.value {
                    Some(value) => value.clone(),
                    None => (!check.not).into(),
                },
                found,
            });
        }
        Ok(())
    }

    fn final_checks(&mut self) -> Result<(), Stop> {
        for c in 0..self.record.checks.len() {
            if self.record.checks[c].at.is_none() {
                self.check(c, None)?;
            }
        }
        Ok(())
    }

    /// Does the action at `i` of `seat`'s queue if Vellum offers it now.
    fn try_action(
        &mut self,
        seat: usize,
        i: usize,
        action: &TimedAction,
        d: &Decision<L>,
    ) -> Result<bool, Stop> {
        if let Some(name) = &action.on_stack
            && !self.on_stack(name)
        {
            return Ok(false);
        }
        let player = d.decider;
        let done = match action.verb {
            Verb::Concede => {
                self.act(Action::Concede { player })
                    .map_err(Stop::Unplayable)?;
                true
            }
            Verb::PlayLand | Verb::Cast => self.try_card(action, d)?,
            Verb::Activate | Verb::Mana => {
                let abilities = self.abilities_matching(
                    player,
                    action.card.as_deref(),
                    action.ability.as_deref().unwrap_or_default(),
                    action.verb == Verb::Mana,
                );
                if !abilities.is_empty() {
                    self.queues[seat][i].matched = true;
                }
                self.try_ability(action, &abilities, d)?
            }
            Verb::Wait => false,
        };
        if done {
            self.queues[seat][i].done = true;
        }
        Ok(done)
    }

    fn on_stack(&self, name: &str) -> bool {
        let state = self.live.state();
        state.stack().iter().any(|entry| {
            entry
                .object()
                .is_some_and(|object| state.name(self.live.table(), object.slot) == name)
        })
    }

    /// The places of the kickers that are paid at most once, among the casting options of the
    /// face that `offered` casts.
    fn kickers(&self, offered: Option<&Action>) -> Vec<u8> {
        let Some(&Action::Cast { card, face, .. }) = offered else {
            return Vec::new();
        };
        let Some(def) = self.cards.get(card) else {
            return Vec::new();
        };
        (0u8..)
            .zip(def.face(face).casting)
            .filter(|(_, option)| matches!(option, vellum_card::CastingOption::Kicker { .. }))
            .map(|(i, _)| i)
            .collect()
    }

    fn try_card(&mut self, action: &TimedAction, d: &Decision<L>) -> Result<bool, Stop> {
        let wanted = action.card.as_deref().unwrap_or_default();
        let offered: Vec<Action> = (self.live.picks(d).into_iter())
            .map(|(_, offered)| offered)
            .filter(|offered| match *offered {
                Action::PlayLand { card, .. } => {
                    // A modal double-faced card's land may be its back face.
                    action.verb == Verb::PlayLand
                        && (card == wanted
                            || self.cards.get(card).is_some_and(|def| {
                                (def.faces.iter()).any(|face| {
                                    face.name == wanted && face.types.contains(Types::LAND)
                                })
                            }))
                }
                Action::Cast { card, face, .. } => {
                    action.verb == Verb::Cast && self.names_face(card, Some(face), wanted)
                }
                _ => false,
            })
            .collect();
        // XMage asks a yes or no for each kicker a spell lists, payable or not, and Vellum
        // offers one cast for each set of them that can be paid.
        let kickers = self.kickers(offered.first());
        if !kickers.is_empty() {
            let mut paid = vellum_card::Castings::NONE;
            let mut answered = 0;
            let before = self.answers.choices(d.decider);
            for &i in &kickers {
                let Some(yes) = self.answers.optional_cost(d.decider) else {
                    break;
                };
                answered += 1;
                if yes {
                    paid = paid.with(i);
                }
            }
            if answered == kickers.len() {
                let wanted_cast = offered
                    .iter()
                    .find(|o| matches!(o, Action::Cast { costs, .. } if *costs == paid));
                let Some(&cast) = wanted_cast else {
                    self.answers.restore_choices(d.decider, before);
                    return Ok(false);
                };
                self.answers.aim(d.decider, &action.targets);
                self.act(cast).map_err(Stop::Unplayable)?;
                return Ok(true);
            }
        }
        let plain = offered.iter().position(|offered| {
            !matches!(offered, Action::Cast { costs, .. } if *costs != vellum_card::Castings::NONE)
        });
        let chosen = match offered.len() {
            0 => return Ok(false),
            1 => 0,
            // XMage asks whether to pay an optional cost; Vellum offers each way to cast.
            _ => match (self.answers.optional_cost(d.decider), plain) {
                (Some(true), _) => offered
                    .iter()
                    .enumerate()
                    .find(|&(i, _)| Some(i) != plain)
                    .map_or(0, |(i, _)| i),
                (Some(false), Some(plain)) => plain,
                _ => {
                    return Err(Stop::Unanswered(format!("which way to cast {wanted}")));
                }
            },
        };
        self.answers.aim(d.decider, &action.targets);
        self.act(offered[chosen]).map_err(Stop::Unplayable)?;
        Ok(true)
    }

    /// Whether `wanted` names this cast of `card`. `XMage` casts an adventure or one half of a
    /// split card by that face's own name.
    fn names_face(&self, card: &str, face: Option<vellum_card::FaceIx>, wanted: &str) -> bool {
        match face.zip(self.cards.get(card)) {
            Some((face, def)) => {
                def.face_name(face) == wanted || (wanted.contains("//") && card == wanted)
            }
            None => card == wanted,
        }
    }

    /// For a card with several faces, its name and whether `priority` offers to cast the face
    /// `wanted` names. `named` is the card's name, or the face's where the test gave that.
    /// None for a card of one face, or with no priority to ask.
    pub(super) fn face_offered(
        &self,
        priority: Option<&Decision<L>>,
        named: &'static str,
        wanted: &str,
    ) -> Option<(&'static str, bool)> {
        let d = priority?;
        let def = self.cards.get(named).or_else(|| {
            (self.record.setup.iter())
                .filter_map(|s| self.cards.get(&s.card))
                .find(|def| def.faces.iter().any(|face| face.name == named))
        })?;
        if def.faces.len() < 2 {
            return None;
        }
        let offered = self.live.picks(d).into_iter().any(|(_, offered)| {
            matches!(offered, Action::Cast { card, face, .. }
                if card == def.name && self.names_face(card, Some(face), wanted))
        });
        Some((def.name, offered))
    }

    /// The first card of `player`'s with an ability whose text starts with `wanted`, and
    /// whether `d`, their priority, offers one that does.
    pub(super) fn card_with_ability(
        &self,
        d: &Decision<L>,
        player: Seat,
        wanted: &str,
    ) -> Option<(&'static str, bool)> {
        let found = self.abilities_matching(player, None, wanted, false);
        let offered = found.iter().any(|(action, _)| {
            vellum_scenario::answer(self.live.table(), self.live.state(), d, action).is_some()
        });
        found.first().and_then(|(action, _)| match action {
            Action::Activate { card, .. } => Some((*card, offered)),
            _ => None,
        })
    }

    /// The scenario actions activating each ability, on `player`'s objects named `only`, whose
    /// text starts with `wanted`.
    fn abilities_matching(
        &self,
        player: Seat,
        only: Option<&str>,
        wanted: &str,
        mana: bool,
    ) -> Vec<(Action, String)> {
        let (state, table) = (self.live.state(), self.live.table());
        let zones = [vellum_card::Zone::Hand, vellum_card::Zone::Graveyard];
        let slots = (state.battlefield().iter().copied())
            .filter(|&slot| state.controller(slot) == player)
            .chain(
                zones
                    .into_iter()
                    .chain([vellum_card::Zone::Exile])
                    .flat_map(|zone| {
                        let cards = state.zone(ZoneKey::Of(player, zone));
                        state.unstacked(cards).sorted(|slot| slot)
                    }),
            );
        let mut found = Vec::new();
        for slot in slots {
            let card = state.name(table, slot);
            let definition = self.cards.get(state.definition_name(table, slot));
            if only.is_some_and(|wanted| {
                wanted != card
                    && definition.is_none_or(|def| {
                        def.name != wanted && !def.faces.iter().any(|f| f.name == wanted)
                    })
            }) {
                continue;
            }
            for (id, ability) in state.abilities(table, slot) {
                if (ability.kind() == vellum_card::AbilityKind::Mana) != mana {
                    continue;
                }
                let face = state.object(slot).face();
                let text = match definition {
                    Some(def) if !face.is_face_down() => {
                        vellum_card_text::render_ability_of(def, face, ability)
                    }
                    _ => vellum_card_text::render_ability(ability),
                };
                let names = definition
                    .into_iter()
                    .flat_map(|def| def.faces.iter().map(|f| f.name).chain([def.name]))
                    .chain([card]);
                let text = normalized(&text, names.clone());
                if text.starts_with(&normalized(wanted, names)) {
                    let activate = Action::Activate {
                        player,
                        card,
                        ability: id,
                    };
                    found.push((activate, text));
                }
            }
        }
        found
    }

    fn try_ability(
        &mut self,
        action: &TimedAction,
        abilities: &[(Action, String)],
        d: &Decision<L>,
    ) -> Result<bool, Stop> {
        let (state, table) = (self.live.state(), self.live.table());
        // A mana ability is offered only once it is the next action, so it is just tried.
        let offered: Vec<&(Action, String)> = (abilities.iter())
            .filter(|(activate, _)| {
                action.verb == Verb::Mana
                    || vellum_scenario::answer(table, state, d, activate).is_some()
            })
            .collect();
        if offered.windows(2).any(|pair| pair[0].1 != pair[1].1) {
            return Err(Stop::Unmatched(format!(
                "{} matches several abilities",
                action.ability.as_deref().unwrap_or_default()
            )));
        }
        let Some(&&(activate, _)) = offered.first() else {
            return Ok(false);
        };
        self.answers.aim(d.decider, &action.targets);
        match self.act(activate) {
            Ok(()) => Ok(true),
            Err(_) if action.verb == Verb::Mana => Ok(false),
            Err(why) => Err(Stop::Unplayable(why)),
        }
    }
}

/// An ability's text as it is compared: its card's names and "this creature" and the like as
/// "{this}", lower case, with single spaces.
fn normalized<'a>(text: &str, names: impl Iterator<Item = &'a str>) -> String {
    let mut text = text.to_lowercase();
    let kinds = [
        "creature",
        "artifact",
        "land",
        "enchantment",
        "permanent",
        "spell",
        "aura",
        "equipment",
        "vehicle",
        "token",
        "card",
    ];
    for name in names.map(str::to_lowercase).filter(|name| !name.is_empty()) {
        text = text.replace(&name, "{this}");
    }
    for kind in kinds {
        text = text.replace(&format!("this {kind}"), "{this}");
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
