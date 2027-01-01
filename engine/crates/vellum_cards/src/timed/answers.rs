//! The test's queues of answers, targets, attacks and blocks, and how each decision takes one.
//! Nothing here invents an answer: a decision takes what the test says, or its only candidate.

use vellum_card::Purpose;
use vellum_engine::{Decision, DecisionKind, Layout, Seat};
use vellum_scenario::{Action, Live, Pick};

use super::{Answer, Queues, Record, Single, Stop, Target};

pub(super) type Queue = Vec<Vec<Single>>;

#[derive(Default)]
struct Player {
    choices: Queue,
    targets: Queue,
    modes: Queue,
}

pub(super) struct Answers {
    players: [Player; 4],
    /// The targets of the action being cast or activated, not yet asked for.
    aim: Option<(Seat, Vec<Target>)>,
    attacks: Vec<bool>,
    blocks: Vec<bool>,
    /// The attack and block whose target is asked next.
    attack: Option<usize>,
    block: Option<usize>,
    /// How many forced answers have been taken from the queues.
    forced: usize,
    /// Targets of earlier actions the game never asked for.
    unaimed: Vec<String>,
    /// Which candidate the first payment with several takes.
    pub(super) plan: usize,
    /// How many candidates that payment had, or 0 before it.
    pub(super) plans: usize,
}

fn queue(entries: &[Answer]) -> Queue {
    (entries.iter())
        .map(|entry| match entry {
            Answer::Many(singles) => singles.clone(),
            Answer::One(single) => vec![single.clone()],
        })
        .collect()
}

/// Whether the candidate `pick` is the one a test calls `text`.
fn called(pick: Pick, text: &str) -> bool {
    let card = |card: &str| card == text || text.strip_suffix(" Token") == Some(card);
    match pick {
        // XMage names playing a land from an offer "Play <land>".
        Pick::Card { card: name } if text.strip_prefix("Play ") == Some(name) => true,
        Pick::Card { card: name }
        | Pick::Trigger { card: name, .. }
        | Pick::Cast { card: name, .. }
        | Pick::Band { card: name, .. } => card(name),
        Pick::Named { name } | Pick::Door { door: name, .. } => name.eq_ignore_ascii_case(text),
        Pick::Number { n } => text.parse() == Ok(n),
        Pick::Yes => text == "Yes",
        Pick::No => text == "No",
        _ => false,
    }
}

fn answers(single: &Single, pick: Pick) -> bool {
    match single {
        Single::Text(text) => called(pick, text),
        Single::Flag(yes) => pick == if *yes { Pick::Yes } else { Pick::No },
        Single::Skip { skip } => *skip && matches!(pick, Pick::Done | Pick::No | Pick::Pass),
        Single::Amount { amount: n } | Single::X { x: n } => pick == (Pick::Number { n: *n }),
        Single::Player { player } => {
            pick == (Pick::Player {
                player: player.seat(),
            })
        }
    }
}

fn aims(target: &Target, pick: Pick) -> bool {
    match target {
        Target::Name(name) => called(pick, name),
        Target::Player { player } => {
            pick == (Pick::Player {
                player: player.seat(),
            })
        }
    }
}

/// Whether `group` is one target of a divided effect, as `XMage` answers it: the target and the
/// amount it gets (`bears^X=2`).
fn divided(group: &[Single]) -> bool {
    matches!(
        group,
        [Single::Text(_) | Single::Player { .. }, Single::X { .. }]
    )
}

/// Takes the first answer of `queue` that names one of `picks`.
fn take(queue: &mut Queue, picks: &[Pick]) -> Option<Pick> {
    for (i, group) in queue.iter_mut().enumerate() {
        for (j, single) in group.iter().enumerate() {
            if let Some(&pick) = picks.iter().find(|&&pick| answers(single, pick)) {
                // The amount of a divided target goes with the target.
                if j == 0 && divided(group) {
                    group.clear();
                } else {
                    group.remove(j);
                }
                if group.is_empty() {
                    queue.remove(i);
                }
                return Some(pick);
            }
        }
    }
    None
}

/// The queue's next entry, when it is a lone yes or no.
fn head_flag(queue: &Queue) -> Option<bool> {
    match queue.first()?.as_slice() {
        [Single::Flag(yes)] => Some(*yes),
        _ => None,
    }
}

impl Answers {
    pub(super) fn new(record: &Record) -> Answers {
        let players = [
            super::SeatName::A,
            super::SeatName::B,
            super::SeatName::C,
            super::SeatName::D,
        ]
        .map(|name| {
            let empty = Queues::default();
            let given = record.answers.get(&name).unwrap_or(&empty);
            Player {
                choices: queue(&given.choices),
                targets: queue(&given.targets),
                modes: queue(&given.modes),
            }
        });
        Answers {
            players,
            aim: None,
            attacks: vec![false; record.attacks.len()],
            blocks: vec![false; record.blocks.len()],
            attack: None,
            block: None,
            forced: 0,
            unaimed: Vec::new(),
            plan: 0,
            plans: 0,
        }
    }

    pub(super) fn aim(&mut self, player: Seat, targets: &[Target]) {
        self.end_aim();
        self.aim = Some((player, targets.to_vec()));
    }

    pub(super) fn end_aim(&mut self) {
        if let Some((_, left)) = self.aim.take() {
            self.unaimed
                .extend(left.iter().map(|target| format!("target {target:?}")));
        }
    }

    /// Takes `seat`'s choice of the card `name`, which the setup used.
    pub(super) fn choose(&mut self, seat: Seat, name: &'static str) {
        take(&mut self.player(seat).choices, &[Pick::Card { card: name }]);
    }

    fn player(&mut self, seat: Seat) -> &mut Player {
        &mut self.players[usize::from(seat.get())]
    }

    /// The queued yes-or-no answers of `seat`, to put back if the cast they pick is not
    /// offered yet.
    pub(super) fn choices(&mut self, seat: Seat) -> Queue {
        self.player(seat).choices.clone()
    }

    pub(super) fn restore_choices(&mut self, seat: Seat, choices: Queue) {
        self.player(seat).choices = choices;
    }

    /// Whether `seat` pays the optional cost of the spell being cast, if the test says.
    pub(super) fn optional_cost(&mut self, seat: Seat) -> Option<bool> {
        let choices = &mut self.player(seat).choices;
        let yes = head_flag(choices)?;
        choices.remove(0);
        Some(yes)
    }

    fn take_aim(&mut self, seat: Seat, picks: &[Pick]) -> Option<Pick> {
        let (_, targets) = self.aim.as_mut().filter(|(player, _)| *player == seat)?;
        let (i, pick) = targets.iter().enumerate().find_map(|(i, target)| {
            let pick = picks.iter().find(|&&pick| aims(target, pick))?;
            Some((i, *pick))
        })?;
        targets.remove(i);
        Some(pick)
    }

    /// Takes from the queues what the engine answered without asking, as `XMage`'s test
    /// player would have used its entry for the lone candidate.
    pub(super) fn note_forced<L: Layout>(&mut self, record: &Record, live: &Live<L>) {
        let forced: Vec<Action> = live.forced().skip(self.forced).collect();
        self.forced += forced.len();
        let turn = live.state().turn().number();
        for action in forced {
            let Action::Answer { player, kind, pick } = action else {
                continue;
            };
            match kind {
                // A creature that must attack or block beside another is declared by the
                // engine, and the test scripted it.
                DecisionKind::Attacker => {
                    let due = (record.attacks.iter().enumerate()).find(|&(i, a)| {
                        !self.attacks[i]
                            && a.player.seat() == player
                            && a.turn == turn
                            && called(pick, &a.card)
                    });
                    if let Some((i, _)) = due {
                        self.attacks[i] = true;
                    }
                }
                DecisionKind::Blocker => {
                    let due = (record.blocks.iter().enumerate()).find(|&(i, b)| {
                        !self.blocks[i]
                            && b.player.seat() == player
                            && b.turn == turn
                            && called(pick, &b.card)
                    });
                    if let Some((i, _)) = due {
                        self.blocks[i] = true;
                    }
                }
                DecisionKind::Target => {
                    if self.take_aim(player, &[pick]).is_none()
                        && take(&mut self.player(player).targets, &[pick]).is_none()
                    {
                        take(&mut self.player(player).choices, &[pick]);
                    }
                }
                DecisionKind::Mode => {
                    take(&mut self.player(player).modes, &[pick]);
                }
                DecisionKind::ChooseObject | DecisionKind::ChooseUpTo => {
                    take(&mut self.player(player).choices, &[pick]);
                }
                _ => {}
            }
        }
    }

    /// The answer to `d`, a decision that is not one of priority.
    pub(super) fn answer<L: Layout>(
        &mut self,
        record: &Record,
        live: &Live<L>,
        d: &Decision<L>,
    ) -> Result<Action, Stop> {
        let seat = d.decider;
        let picks: Vec<Pick> = (live.picks(d).into_iter())
            .filter_map(|(_, action)| match action {
                Action::Answer { pick, .. } => Some(pick),
                _ => None,
            })
            .collect();
        let offers = |pick: Pick| {
            let action = Action::answer(seat, d.kind, pick);
            vellum_scenario::answer(live.table(), live.state(), d, &action).is_some()
        };
        let pick = self.pick(record, live, d, &picks, &offers);
        let pick = pick.or_else(|| match picks[..] {
            [only] => Some(only),
            _ => None,
        });
        pick.map(|pick| Action::answer(seat, d.kind, pick))
            .ok_or_else(|| Stop::Unanswered(format!("{:?}", d.kind)))
    }

    fn pick<L: Layout>(
        &mut self,
        record: &Record,
        live: &Live<L>,
        d: &Decision<L>,
        picks: &[Pick],
        offers: &dyn Fn(Pick) -> bool,
    ) -> Option<Pick> {
        let seat = d.decider;
        let turn = live.state().turn().number();
        match d.kind {
            DecisionKind::Attacker => {
                let found = record.attacks.iter().enumerate().find_map(|(i, a)| {
                    let due = !self.attacks[i] && a.player.seat() == seat && a.turn == turn;
                    let pick = picks.iter().find(|&&p| called(p, &a.card))?;
                    due.then_some((i, *pick))
                });
                let Some((i, pick)) = found else {
                    return Some(Pick::Done);
                };
                self.attacks[i] = true;
                self.attack = Some(i);
                Some(pick)
            }
            DecisionKind::AttackTarget => {
                let defender = self
                    .attack
                    .and_then(|i| record.attacks[i].defender.as_ref());
                let player = |p: &&Pick| matches!(p, Pick::Player { .. } | Pick::DefendingPlayer);
                if let Some(target) = defender {
                    let named = picks.iter().find(|&&p| aims(target, p));
                    let defending =
                        matches!(target, Target::Player { .. }) && offers(Pick::DefendingPlayer);
                    named
                        .copied()
                        .or_else(|| defending.then_some(Pick::DefendingPlayer))
                } else {
                    // XMage attacks the opponent where the test names no defender.
                    match picks.iter().filter(player).collect::<Vec<_>>()[..] {
                        [only] => Some(*only),
                        _ => None,
                    }
                }
            }
            DecisionKind::Blocker => {
                let found = record.blocks.iter().enumerate().find_map(|(i, b)| {
                    let due = !self.blocks[i] && b.player.seat() == seat && b.turn == turn;
                    let pick = picks.iter().find(|&&p| called(p, &b.card))?;
                    due.then_some((i, *pick))
                });
                let Some((i, pick)) = found else {
                    return Some(Pick::Done);
                };
                self.blocks[i] = true;
                self.block = Some(i);
                Some(pick)
            }
            DecisionKind::BlockTarget => {
                let attacker = &record.blocks[self.block?].attacker;
                picks.iter().copied().find(|&p| called(p, attacker))
            }
            // The first plan, except in a retry.
            DecisionKind::PaymentPlan if self.plans == 0 && picks.len() > 1 => {
                self.plans = picks.len();
                picks.get(self.plan).copied()
            }
            DecisionKind::PaymentPlan => picks.first().copied(),
            DecisionKind::TargetCount => self.target_count(seat, offers),
            DecisionKind::X => {
                let choices = &mut self.player(seat).choices;
                let (i, n) = choices.iter().enumerate().find_map(|(i, g)| match g[..] {
                    [Single::X { x: n } | Single::Amount { amount: n }] => Some((i, n)),
                    _ => None,
                })?;
                let pick = Pick::Number { n };
                offers(pick).then(|| {
                    choices.remove(i);
                    pick
                })
            }
            DecisionKind::Mode => self.mode(seat, picks, offers),
            DecisionKind::Target => {
                // `XMage` asks whether to choose new targets before it asks for them.
                if d.prompt.purpose == Purpose::Retarget {
                    let choices = &mut self.player(seat).choices;
                    if head_flag(choices) == Some(true) {
                        choices.remove(0);
                    }
                }
                self.take_aim(seat, picks)
                    .or_else(|| take(&mut self.player(seat).targets, picks))
                    .or_else(|| take(&mut self.player(seat).choices, picks))
            }
            _ => self.choice(seat, picks),
        }
    }

    fn choice(&mut self, seat: Seat, picks: &[Pick]) -> Option<Pick> {
        let choices = &mut self.player(seat).choices;
        // XMage asks "may you" before the choice itself; Vellum offers declining with it.
        let declining =
            (picks.iter().copied()).find(|p| matches!(p, Pick::Done | Pick::No | Pick::Pass));
        if let (Some(yes), Some(declining)) = (head_flag(choices), declining)
            && !picks.contains(&Pick::Yes)
        {
            choices.remove(0);
            if !yes {
                return Some(declining);
            }
            return take(choices, picks).or_else(|| {
                match picks
                    .iter()
                    .filter(|&&p| p != declining)
                    .collect::<Vec<_>>()[..]
                {
                    [only] => Some(*only),
                    _ => None,
                }
            });
        }
        take(choices, picks)
    }

    /// How many targets: as many as the action or the next answer names.
    fn target_count(&mut self, seat: Seat, offers: &dyn Fn(Pick) -> bool) -> Option<Pick> {
        let aimed = (self.aim.as_ref())
            .filter(|(player, targets)| *player == seat && !targets.is_empty())
            .map(|(_, targets)| targets.len());
        let named = aimed.or_else(|| {
            let player = self.player(seat);
            let skipped = |g: &[Single]| matches!(g, [Single::Skip { skip: true }]);
            if player.targets.first().is_some_and(|g| skipped(g)) {
                player.targets.remove(0);
                return Some(0);
            }
            // Each target of a divided effect is an answer of its own.
            let shares = player.targets.iter().take_while(|g| divided(g)).count();
            if shares > 0 {
                return Some(shares);
            }
            (player.targets.first())
                .or_else(|| player.choices.first())
                .map(Vec::len)
        })?;
        (0..=named as u64)
            .rev()
            .map(|n| Pick::Number { n })
            .find(|&pick| offers(pick))
    }

    /// `XMage` numbers modes from 1; Vellum from 0.
    fn mode(&mut self, seat: Seat, picks: &[Pick], offers: &dyn Fn(Pick) -> bool) -> Option<Pick> {
        let modes = &mut self.player(seat).modes;
        let number = modes.first().and_then(|g| match &g[..] {
            [Single::Text(text)] => text.parse::<u64>().ok()?.checked_sub(1),
            _ => None,
        });
        if let Some(n) = number {
            let pick = Pick::Number { n };
            return offers(pick).then(|| {
                modes.remove(0);
                pick
            });
        }
        take(modes, picks)
    }

    /// What the game never asked for.
    pub(super) fn unused(&mut self, record: &Record) -> Vec<String> {
        self.end_aim();
        let mut unused = std::mem::take(&mut self.unaimed);
        for player in &self.players {
            for (name, queue) in [
                ("choice", &player.choices),
                ("target", &player.targets),
                ("mode", &player.modes),
            ] {
                unused.extend(
                    (queue.iter().flatten())
                        // A skip says to choose no more, which may go without asking.
                        .filter(|single| !matches!(single, Single::Skip { .. }))
                        // XMage asks how to cast even when only one way can be paid,
                        // which the game then takes without asking.
                        .filter(|single| {
                            !matches!(single, Single::Text(text) if text.starts_with("Cast with "))
                        })
                        .map(|single| format!("{name} {single:?}")),
                );
            }
        }
        for (attack, _) in record.attacks.iter().zip(&self.attacks).filter(|p| !*p.1) {
            unused.push(format!("attack by {}", attack.card));
        }
        for (block, _) in record.blocks.iter().zip(&self.blocks).filter(|p| !*p.1) {
            unused.push(format!("block by {}", block.card));
        }
        unused
    }
}
