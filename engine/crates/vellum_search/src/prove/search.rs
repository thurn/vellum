//! The search inside the prover: iterative deepening on the prover's own decisions, with the
//! engine played forward between them.
//!
//! - **Shape.** Each round searches every line of at most `depth` own decisions with more
//!   than one candidate tried, for `depth` from 1 to the settings' `max_depth`. Another
//!   player's decision is answered with a pass, a no, a finish or a keep where one is offered,
//!   else its first candidate. An own decision with one candidate is applied silently.
//! - **Leaves.** A win for the prover's player proves the line. Any other end of the game, a
//!   turn past the settings' `turns`, or a line that learns part of the player's library fails
//!   it. A world that runs out of its layout's capacity, or a budget of steps spent, ends the
//!   whole attempt unproven. At each own priority, a shortcut of the table that wins from there
//!   ([`crate::shortcut::run`]) is a proven leaf, so a loop of many casts costs no depth.
//! - **Knowledge.** Before each transition the search takes the player's library cards they
//!   don't know. If some but not all of them are known after it, the line learned part of the
//!   library's order, which the player's real game does not say, and it is cut.
//! - **Transpositions.** A state (with the pile picks of the resolution under way) shown not
//!   to win within some depth is not searched again at that depth or less, across rounds.
//! - **No empty main-phase pass.** At the player's own priority in their first main phase with
//!   an empty stack and no creature they control, passing only reaches the second main phase
//!   with nothing changed, so ordinary iterative deepening skips it.
//! - **Mana sources.** Try a line that fetches flexible lands and plays the sources
//!   drawn from a pile before spending mana from hand. See [`Attempt::try_order`].
//! - **Saving life.** Once a win gives opponents a turn to attack, try waiting for
//!   the next draw to save life even when the first play and pile are the same.
//! - **Top-first piles.** A choice of objects for a search that offers library cards is a pile
//!   pick. The first `free` picks of a resolution are tried freely, and each later pick takes
//!   the most relevant candidate. Which filler is sound either way, since the pile is part of
//!   the proof, and the line often draws into the filler: on the Doomsday positions of the
//!   prover's tests, the most relevant filler needs a few thousand steps where the least
//!   relevant (counterspells and discard the line never needs) needs over a hundred times as
//!   many. A choice whose candidates are all picks of the resolution
//!   (the order they go on top in) is answered in pick order, first pick on top. `free` grows
//!   from 0 to the most picks a resolution has made: a pile card the line never reaches does
//!   not change its outcome, and one it reaches is chosen freely at a larger `free`.
//! - **Copies in a library.** When choosing an object, try only the first of the player's
//!   library cards with the same definition and status.
//! - **Move ordering.** Try more relevant cards first and pass last. Break ties by card
//!   index so that dealing hidden cards into different slots does not reorder the search.

use std::cell::OnceCell;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use vellum_engine::sorting;

use vellum_engine::card::{
    Ability, Behavior, Effect, Found as Destination, ObjectAbility, Quantities, Replacement,
    ShortcutDef, Types,
};
use vellum_engine::profile::Limits;
use vellum_engine::table::ManaFace;
use vellum_engine::{
    Bitboard, Candidates, Choice, Decision, DecisionKind, GameTable, Layout, Opt, Outcome, Profile,
    Replay, Scratch, Seat, StallReason, State, Step, TurnStep, Zone, ZoneKey, apply, next, observe,
};

use super::{Planned, Proof, ProveSettings, Win};
use crate::bounded::Quantity as _;

/// One call's search: its budget, its transposition table and the proofs it has found.
pub(super) struct Attempt<'a, 't, L: Layout> {
    t: &'t GameTable,
    me: Seat,
    settings: ProveSettings,
    shortcuts: &'a [&'static ShortcutDef],
    /// The rollout policy that blocks for the opponents after a shortcut that wins by attacking.
    finisher: Option<&'a crate::RolloutPolicy>,
    /// The policy that values the permanents a card is thrown at, built for the first throw.
    thrower: OnceCell<crate::RolloutPolicy>,
    x: &'a mut Scratch<L>,
    /// The last turn a line may reach.
    last_turn: u16,
    /// State keys shown not to win, to the largest depth they were searched to.
    failed: HashMap<u64, u16>,
    /// The pile picks along the line being searched, in the order picked.
    picks: Vec<L::Slot>,
    /// The most picks one resolution has made so far.
    most_picks: usize,
    /// The candidates to try at each level of the line, kept so that no node allocates.
    orders: Vec<Vec<Choice>>,
    /// The line's first answer, which with its pile tells proofs apart, and its index.
    first: Option<Planned<L>>,
    first_choice: Option<Choice>,
    /// The proofs found, which a further proof must differ from.
    found: Vec<Proof<L>>,
    /// Whether the budget or the world's capacity ended the attempt before every line within
    /// the settings was searched.
    aborted: bool,
    /// Whether a state's key includes the line's first answer, which it must once a proof
    /// has been found: a state that fails under one first answer may win under another.
    keyed_by_first: bool,
    order: Order,
}

/// The normal search and two bounded depth-first searches.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Order {
    Normal,
    FetchFirst,
    /// Keep more life than the first proof left for an attack.
    SaveLife(i32),
}

/// What a node's search found.
enum Found<L: Layout> {
    /// A win, by the line from here, last answer first.
    Won(Proof<L>),
    No,
    /// The budget ran out, or the world ran out of capacity: the attempt ends.
    Abort,
}

/// What playing on from an answer reached.
enum Leaf<L: Layout> {
    Won,
    Dead,
    Abort,
    Decide(Decision<L>),
}

/// History that matters to the rest of a line.
#[derive(Clone, Copy, Default)]
struct Ctx {
    /// Where the picks of the resolution under way begin in [`Attempt::picks`].
    open: usize,
    /// How many picks of a resolution are chosen freely.
    free: usize,
    /// The lowest life from the change of turn through the win. Later
    /// payments still have to be affordable after combat damage.
    life: Option<i32>,
}

/// What a decision is to the pile rule.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Pick,
    Arrange,
    Other,
}

impl<'a, 't, L: Layout> Attempt<'a, 't, L> {
    pub(super) fn new(
        t: &'t GameTable,
        me: Seat,
        settings: ProveSettings,
        shortcuts: &'a [&'static ShortcutDef],
        finisher: Option<&'a crate::RolloutPolicy>,
        x: &'a mut Scratch<L>,
    ) -> Self {
        Self {
            t,
            me,
            settings,
            shortcuts,
            finisher,
            thrower: OnceCell::new(),
            x,
            last_turn: 0,
            failed: HashMap::new(),
            picks: Vec::new(),
            most_picks: 0,
            orders: Vec::new(),
            first: None,
            first_choice: None,
            found: Vec::new(),
            aborted: false,
            keyed_by_first: false,
            order: Order::Normal,
        }
    }

    /// Up to `n` proofs from `d` in `world` and whether the search was cut short.
    pub(super) fn run(
        mut self,
        world: &State<L>,
        d: &Decision<L>,
        n: usize,
    ) -> (Vec<Proof<L>>, bool) {
        let mut root = world.clone();
        self.x.counts.copied();
        // A line plays many more decisions in a turn than a search's profile allows.
        root.set_profile(Profile {
            limits: Limits::PLAYER,
            ..root.profile()
        });
        self.last_turn = root.turn().number().saturating_add(self.settings.turns);
        while self.found.len() < n {
            match self.deepen(&root, d) {
                Some(mut proof) => {
                    proof.line.reverse();
                    self.found.push(proof);
                    if !self.keyed_by_first {
                        self.keyed_by_first = true;
                        self.failed.clear();
                    }
                }
                None => break,
            }
        }
        (self.found, self.aborted)
    }

    /// Fetching a source or waiting for a draw can take more decisions
    /// than spending what we have now. Try each order once, with at most
    /// a quarter of the remaining steps and the usual pile filler.
    fn try_order(&mut self, root: &State<L>, d: &Decision<L>) -> Option<Proof<L>> {
        if d.kind != DecisionKind::Priority || !self.own_main(root) {
            return None;
        }
        self.order = match self.found.as_slice() {
            [] if self.fetch(root, d).is_some() || self.holds_pile_and_win(root) => {
                Order::FetchFirst
            }
            [proof] => {
                let life = proof.win.life?;
                if life >= root.player(self.me).life().quantity() {
                    return None;
                }
                Order::SaveLife(life)
            }
            _ => return None,
        };
        let steps = self.settings.steps;
        let spent = self.x.counts.decision_work();
        self.settings.steps = spent + steps.saturating_sub(spent) / 4;
        self.first = None;
        self.first_choice = None;
        let found = self.search(root, d, self.settings.max_depth, Ctx::default(), 0);
        self.order = Order::Normal;
        self.settings.steps = steps;
        // A failure with these restricted choices says nothing about other lines.
        self.failed.clear();
        match found {
            Found::Won(proof) => Some(proof),
            Found::Abort | Found::No => None,
        }
    }

    /// A shorter proof can spend all available mana and skip a land drop.
    /// When both the pile spell and the win are in hand, also try playing
    /// the sources first, even if the player has already fetched.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the castable faces of known cards in hand"
    )]
    fn holds_pile_and_win(&self, s: &State<L>) -> bool {
        if !self.t.win_goal(self.me).contains(Quantities::OWN_LIBRARY) {
            return false;
        }
        let hand = s.zone(ZoneKey::Of(self.me, Zone::Hand)) & s.knowledge()[self.me.index()];
        hand.any(|slot| crate::values::library_win_on_entry(s.definition(slot).face(self.t)))
            && hand.any(|slot| {
                s.definition(slot)
                    .face(self.t)
                    .abilities
                    .iter()
                    .any(|a| matches!(a.body(), Behavior::Data(e) if e.empties_own_library()))
            })
    }

    fn own_main(&self, s: &State<L>) -> bool {
        s.stack().is_empty()
            && s.turn().active() == self.me
            && matches!(
                s.turn().step(),
                TurnStep::PrecombatMain | TurnStep::PostcombatMain
            )
    }

    /// In both depth-first searches let spells and abilities resolve and take priority actions
    /// only in our main phases. Do not force activating a fetch land after a library pile has
    /// been prepared. The plan check still tries the opponents' responses.
    fn preferred_choice(&self, s: &State<L>, d: &Decision<L>) -> Option<Choice> {
        match d.kind {
            DecisionKind::Priority if !self.own_main(s) => Some(passive(d)),
            DecisionKind::Priority if self.order == Order::FetchFirst && self.picks.is_empty() => {
                self.fetch(s, d)
            }
            DecisionKind::ChooseUpTo
                if self.order == Order::FetchFirst && d.prompt.purpose.is_search() =>
            {
                self.source(s, d)
            }
            _ => None,
        }
    }

    #[allow(
        clippy::disallowed_methods,
        reason = "reads the printed ability offered by the land"
    )]
    fn fetch(&self, s: &State<L>, d: &Decision<L>) -> Option<Choice> {
        (0..d.len()).map(Choice::at).find(|&c| {
            let Some(Opt::Activate {
                slot,
                ability: ObjectAbility::Own(i),
            }) = d.candidates.option(c)
            else {
                return false;
            };
            if s.object(slot).zone() != Zone::Battlefield
                || !s.derived(slot).types.contains(Types::LAND)
            {
                return false;
            }
            let face = s.definition(slot).face(self.t);
            face.abilities.get(i.index()).is_some_and(|a| {
                matches!(
                    a.body(),
                    Behavior::Data(Effect::Search {
                        found: Destination::OntoBattlefield | Destination::ThatCardOntoBattlefield,
                        ..
                    })
                )
            })
        })
    }

    /// Prefer a land that can tap immediately and makes the most kinds of mana.
    /// The engine decides what it can actually pay for after it enters.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face the chosen card would enter with"
    )]
    fn source(&self, s: &State<L>, d: &Decision<L>) -> Option<Choice> {
        (0..d.len())
            .map(Choice::at)
            .filter_map(|c| {
                let Opt::Object(slot) = d.candidates.option(c)? else {
                    return None;
                };
                if !s.knows(self.me, slot) {
                    return None;
                }
                let def = s.definition(slot);
                let ManaFace::Plain { kinds, .. } = def.facts(self.t).mana else {
                    return None;
                };
                let face = def.face(self.t);
                if !face.types.contains(Types::LAND) {
                    return None;
                }
                let tapped = face
                    .abilities
                    .iter()
                    .any(|a| a.replacement() == Some(&Replacement::ENTERS_TAPPED));
                Some((
                    (tapped, Reverse(kinds.count_ones()), def.record(self.t).0),
                    c,
                ))
            })
            .min_by_key(|&(rank, _)| rank)
            .map(|(_, c)| c)
    }

    /// The first proof not yet found, deepening for each number of free picks in turn.
    fn deepen(&mut self, root: &State<L>, d: &Decision<L>) -> Option<Proof<L>> {
        if let Some(proof) = self.try_order(root, d) {
            return Some(proof);
        }
        let mut free = 0;
        loop {
            for depth in 1..=self.settings.max_depth {
                self.picks.clear();
                self.first = None;
                self.first_choice = None;
                let ctx = Ctx {
                    free,
                    ..Ctx::default()
                };
                match self.search(root, d, depth, ctx, 0) {
                    Found::Won(proof) => return Some(proof),
                    Found::Abort => {
                        self.aborted = true;
                        return None;
                    }
                    Found::No => {}
                }
            }
            if free >= self.most_picks {
                return None;
            }
            free += 1;
        }
    }

    fn search(
        &mut self,
        s: &State<L>,
        d: &Decision<L>,
        depth: u16,
        ctx: Ctx,
        level: usize,
    ) -> Found<L> {
        if self.orders.len() <= level {
            self.orders.resize_with(level + 1, Vec::new);
        }
        let mut order = std::mem::take(&mut self.orders[level]);
        let found = self.search_with(s, d, depth, ctx, level, &mut order);
        self.orders[level] = order;
        found
    }

    fn search_with(
        &mut self,
        s: &State<L>,
        d: &Decision<L>,
        depth: u16,
        mut ctx: Ctx,
        level: usize,
        order: &mut Vec<Choice>,
    ) -> Found<L> {
        let role = self.role(s, d, ctx);
        if role == Role::Other {
            ctx.open = self.picks.len();
        }
        self.allowed(s, d, ctx, role, order);
        // Charge even a preferred activation against the depth limit. A land can
        // fetch another land with an activation of its own.
        let branches = order.len() > 1 || (self.order != Order::Normal && role == Role::Other);
        if branches && depth == 0 {
            return Found::No;
        }
        let key = self.key(s, ctx, level);
        if self.failed.get(&key).is_some_and(|&had| had >= depth) {
            return Found::No;
        }
        if d.kind == DecisionKind::Priority && !self.shortcuts.is_empty() {
            let mut copy = s.clone();
            self.x.counts.copied();
            if crate::shortcut::run(self.t, &mut copy, d, self.shortcuts, self.finisher, self.x)
                && copy.winners().contains(self.me)
                && let Some(proof) = self.win(&copy, ctx)
            {
                return Found::Won(proof);
            }
        }
        let below = if branches { depth - 1 } else { depth };
        for &c in order.iter() {
            if self.spent() {
                return Found::Abort;
            }
            if level == 0 {
                self.first = Some(Planned::of(s, d, c));
                self.first_choice = Some(c);
            }
            let picked = role == Role::Pick;
            if picked {
                self.picks.extend(d.candidates.object(c));
                self.most_picks = self.most_picks.max(self.picks.len() - ctx.open);
            }
            let mut child = s.clone();
            self.x.counts.copied();
            let mut path = ctx;
            let found = match self.advance(&mut child, c, &mut path) {
                Leaf::Won => self.win(&child, path).map_or(Found::No, Found::Won),
                Leaf::Dead => Found::No,
                Leaf::Abort => Found::Abort,
                Leaf::Decide(next) => self.search(&child, &next, below, path, level + 1),
            };
            match found {
                Found::Won(mut proof) => {
                    proof.line.push(Planned::of(s, d, c));
                    return Found::Won(proof);
                }
                Found::Abort => return Found::Abort,
                Found::No => {}
            }
            if picked {
                self.picks.pop();
            }
        }
        self.failed.insert(key, depth);
        Found::No
    }

    /// What `d` is to the pile rule: a pick of a card for the top of a library, the order of
    /// the resolution's picks, or neither.
    fn role(&self, s: &State<L>, d: &Decision<L>, ctx: Ctx) -> Role {
        if d.kind != DecisionKind::ChooseObject {
            return Role::Other;
        }
        let Candidates::Objects(offered) = d.candidates else {
            return Role::Other;
        };
        let open = &self.picks[ctx.open..];
        if !open.is_empty() && offered.all(|slot| open.contains(&slot)) {
            return Role::Arrange;
        }
        if d.prompt.purpose.is_search()
            && offered.any(|slot| s.object(slot).zone() == Zone::Library)
        {
            return Role::Pick;
        }
        Role::Other
    }

    /// The candidates of `d` worth trying, in the order to try them, into `order`.
    fn allowed(
        &self,
        s: &State<L>,
        d: &Decision<L>,
        ctx: Ctx,
        role: Role,
        order: &mut Vec<Choice>,
    ) {
        order.clear();
        // Where to throw a card is worked out ([`crate::throws`]). Trying every aim would find
        // the one that this world's random numbers happen to favor.
        if crate::throws::may_ask(d) {
            let policy = self
                .thrower
                .get_or_init(|| crate::RolloutPolicy::new(self.t));
            let mut own = Scratch::unchecked();
            let obs = observe(s, self.t, &mut own, self.me);
            if let Some(c) = crate::throws::answer(policy, self.t, d, || obs) {
                order.push(c);
                return;
            }
        }
        if self.order != Order::Normal
            && let Some(c) = self.preferred_choice(s, d)
        {
            order.push(c);
            return;
        }
        let all = (0..d.len()).map(Choice::at);
        match role {
            Role::Pick if self.picks.len() - ctx.open >= ctx.free => {
                order.extend(all.min_by_key(|&c| self.rank(s, d, c, role)));
                return;
            }
            Role::Arrange => {
                let open = &self.picks[ctx.open..];
                order.extend(all.min_by_key(|&c| {
                    let slot = d.candidates.object(c);
                    open.iter().position(|&p| Some(p) == slot)
                }));
                return;
            }
            Role::Pick | Role::Other => {}
        }
        let skip_pass =
            self.order == Order::Normal && d.kind == DecisionKind::Priority && self.idle_main(s);
        order.extend(all.filter(|&c| !(skip_pass && d.candidates.option(c) == Some(Opt::Pass))));
        if d.kind == DecisionKind::ChooseObject {
            let library = s.zone(ZoneKey::Of(self.me, Zone::Library));
            let mut seen = Bitboard::<L::Slot>::EMPTY;
            order.retain(|&c| {
                // A search can also offer to cast a card. Taking it and casting it are
                // different actions even when they name the same copy.
                let ((Some(slot), _) | (_, Some(Opt::Object(slot)))) =
                    (d.candidates.object(c), d.candidates.option(c))
                else {
                    return true;
                };
                if !library.contains(slot) {
                    return true;
                }
                // The signature includes the card and its status, even effects stored
                // outside the object, and ignores its incarnation and timestamp.
                if seen.any(|other| {
                    s.definition(other).key() == s.definition(slot).key()
                        && s.signature(other) == s.signature(slot)
                }) {
                    return false;
                }
                seen.insert(slot);
                true
            });
        }
        sorting::by_key(order, |&c| self.rank(s, d, c, role));
        if matches!(self.order, Order::SaveLife(_)) && d.kind == DecisionKind::Priority {
            // After the first play, try waiting for the draw. Draw before
            // playing a land so we can spend its mana before losing it.
            let wait = self.first.is_some() && s.turn().number() < self.last_turn;
            sorting::by_key(order, |&c| match d.candidates.option(c) {
                Some(Opt::Pass) if wait => 0,
                Some(Opt::PlayLand(_) | Opt::PlayLandFace { .. }) => 2,
                Some(Opt::Pass) => 3,
                _ => 1,
            });
        }
        if self.order == Order::FetchFirst && d.kind == DecisionKind::Priority {
            self.order_after_fetch(s, d, order);
        }
    }

    /// Before building a pile, try paying for it with a mana spell so lands
    /// stay untapped for the draw and the win. Once we have a pile, try the
    /// cards drawn from it and cycling with an untapped source. Otherwise
    /// wait for the next draw before sacrificing a source to cycle.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face and ability offered for casting or cycling"
    )]
    fn order_after_fetch(&self, s: &State<L>, d: &Decision<L>, order: &mut [Choice]) {
        let library_goal = self.t.win_goal(self.me).contains(Quantities::OWN_LIBRARY);
        if self.picks.is_empty() {
            if library_goal {
                sorting::by_key(order, |&c| {
                    let Some(Opt::Cast { slot, how }) = d.candidates.option(c) else {
                        return true;
                    };
                    let (face, costs) = how.parts();
                    let card = s.definition(slot).record(self.t).0;
                    let spell = self.t.def(card).face(face).spell_ability_with(costs);
                    !matches!(spell.map(Ability::body), Some(Behavior::Data(e))
                        if e.changes().contains(Quantities::MANA))
                });
            }
            return;
        }
        let has_source = library_goal
            && s.battlefield().iter().any(|&slot| {
                s.controller(slot) == self.me
                    && !s.object(slot).is_tapped()
                    && matches!(
                        s.definition(slot).facts(self.t).mana,
                        ManaFace::Plain { .. }
                    )
            });
        sorting::by_key(order, |&c| {
            let option = d.candidates.option(c);
            let picked = option
                .and_then(|o| o.object_named(s))
                .and_then(|slot| self.picks.iter().rposition(|&p| p == slot));
            let cycling = || {
                let Some(Opt::Activate {
                    slot,
                    ability: ObjectAbility::Own(i),
                }) = option
                else {
                    return false;
                };
                let face = s.definition(slot).face(self.t);
                face.abilities
                    .get(i.index())
                    .is_some_and(Ability::is_cycling)
            };
            let try_now = has_source && (picked.is_some() || cycling());
            (
                !try_now,
                s.turn().number() < self.last_turn && option != Some(Opt::Pass),
                Reverse(picked),
                // Make the land drop before casting from hand so the line
                // can still pay after losing a source.
                !matches!(option, Some(Opt::PlayLand(_) | Opt::PlayLandFace { .. })),
            )
        });
    }

    /// Whether `s` is in the player's own first main phase with an empty stack and no
    /// creature they control: a pass from there reaches the second main phase unchanged.
    fn idle_main(&self, s: &State<L>) -> bool {
        s.turn().active() == self.me
            && s.turn().step() == TurnStep::PrecombatMain
            && s.stack().is_empty()
            && !s.battlefield().iter().any(|&slot| {
                s.controller(slot) == self.me && s.derived(slot).types.contains(Types::CREATURE)
            })
    }

    /// The same ordering chooses the filler of a pile and the moves to try freely.
    fn rank(
        &self,
        s: &State<L>,
        d: &Decision<L>,
        c: Choice,
        role: Role,
    ) -> (bool, Reverse<u8>, bool, Option<L::Card>) {
        let slot = d
            .candidates
            .object(c)
            .or_else(|| d.candidates.option(c)?.object_named(s));
        let card = slot.map(|slot| s.definition(slot).record(self.t).0);
        let relevance = card.map_or(0, |id| self.t.relevance(id));
        (
            d.candidates.option(c) == Some(Opt::Pass),
            Reverse(relevance),
            role == Role::Pick && slot.is_some_and(|slot| self.redundant_win(s, slot)),
            card,
        )
    }

    /// With a library win in hand, draw into equally relevant cards such as
    /// a mana source before another copy of the win. A source can replace
    /// one the opponent destroys before our next turn.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face of the card offered for the pile"
    )]
    fn redundant_win(&self, s: &State<L>, slot: L::Slot) -> bool {
        let def = s.definition(slot);
        s.knows(self.me, slot)
            && s.zone(ZoneKey::Of(self.me, Zone::Hand))
                .any(|held| s.knows(self.me, held) && s.definition(held).key() == def.key())
            && crate::values::library_win_on_entry(def.face(self.t))
    }

    /// The transposition key of `s` with the open picks of `ctx`: also its number of free
    /// picks, which changes what the rest of a pile may be. Once we have a proof,
    /// paying life before or after a turn passes can reach the same state but
    /// differ in whether another proof would improve on it.
    fn key(&self, s: &State<L>, ctx: Ctx, level: usize) -> u64 {
        let mut h = DefaultHasher::new();
        s.hash(&mut h);
        self.picks[ctx.open..].hash(&mut h);
        ctx.free.hash(&mut h);
        if self.keyed_by_first && level > 0 {
            self.first_choice.hash(&mut h);
            ctx.life.hash(&mut h);
        }
        h.finish()
    }

    /// Whether the steps spent pass the budget.
    fn spent(&self) -> bool {
        self.x.counts.decision_work() > self.settings.steps
    }

    /// Two lines can start with the same play and build the same pile,
    /// but only one may survive an attack before the next draw.
    fn win(&mut self, s: &State<L>, ctx: Ctx) -> Option<Proof<L>> {
        let win = Win {
            turn: s.turn().number(),
            life: ctx.life,
        };
        if self.found.iter().any(|p| {
            p.line.first() == self.first.as_ref() && p.pile == self.picks && !win.safer_than(p.win)
        }) {
            return None;
        }
        Some(Proof {
            line: Vec::new(),
            pile: std::mem::take(&mut self.picks),
            win,
        })
    }

    /// Applies `c` on `s` and plays on to the prover's next decision with more than one
    /// candidate, answering every other player's.
    fn advance(&mut self, s: &mut State<L>, c: Choice, ctx: &mut Ctx) -> Leaf<L> {
        let mut c = c;
        loop {
            let turn = s.turn().number();
            let library = s.zone(ZoneKey::Of(self.me, Zone::Library));
            let unknown = library & !s.knowledge()[self.me.index()];
            apply(s, self.t, self.x, &mut Replay, c);
            let step = next(s, self.t, self.x, &mut Replay);
            // Nobody reads the copy's events.
            self.x.events.drain_tagged().for_each(drop);
            if s.outcome() == Some(Outcome::Stalled(StallReason::Capacity)) || self.spent() {
                return Leaf::Abort;
            }
            if let Order::SaveLife(life) = self.order
                && s.player(self.me).life().quantity() <= life
            {
                return Leaf::Dead;
            }
            let learned = unknown & s.knowledge()[self.me.index()];
            if !learned.is_empty() && learned != unknown {
                return Leaf::Dead;
            }
            // A whole turn can pass silently if nobody has a play.
            if ctx.life.is_some() || s.turn().number() != turn {
                let life = s.player(self.me).life().quantity();
                ctx.life = Some(ctx.life.map_or(life, |low| low.min(life)));
            }
            match step {
                Step::Over(Outcome::Win(winner)) if s.team(self.me).contains(winner) => {
                    return Leaf::Won;
                }
                Step::Over(_) => return Leaf::Dead,
                Step::Decide(d) => {
                    if s.turn().number() > self.last_turn {
                        return Leaf::Dead;
                    }
                    if d.decider == self.me && d.len() > 1 {
                        return Leaf::Decide(d);
                    }
                    c = if d.decider == self.me {
                        Choice(0)
                    } else {
                        passive(&d)
                    };
                }
            }
        }
    }
}

/// Another player's answer: pass, decline, finish or keep where offered, else the first
/// candidate.
pub(crate) fn passive<L: Layout>(d: &Decision<L>) -> Choice {
    (0..d.len())
        .map(Choice::at)
        .find(|&c| {
            matches!(
                d.candidates.option(c),
                Some(Opt::Pass | Opt::No | Opt::Done | Opt::Keep)
            )
        })
        .unwrap_or(Choice(0))
}
