//! A player who leaves a game that goes on (CR 800.4) while a question is open: one they are
//! asked, or one about their cards that another player is asked. A question that nobody can
//! answer any more is closed, and any other stays open without the options that left. Each
//! game seats four players, P0 to P3, and P0 is the active player.

use crate::COMMANDER_FORMAT;
use crate::LAND;
use crate::facade::card::{
    Ability, CardDef, Cost, CostPart, Face, Keywords, ManaCost, ManaSet, Subtype, Subtypes,
    Supertypes, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Seat;
use crate::facade::layout::Layout;
use crate::facade::replacement::event::Event;
use crate::facade::state::{CounterKind, TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, concede, next,
};
use vellum_card::effect::build::{destroy, sacrifice_chosen, target};
use vellum_card::{ChosenKind, Players, Purpose, Replacement};
use vellum_kernel::format::Format;
use vellum_kernel::state::{CastStep, Pending};

mod assist;
mod attack_costs;
mod given_and_chosen;
mod per_opponent;
mod poisoned;
mod returning;
mod stopping;
mod untap_type;

static LEGEND: CardDef = CardDef {
    name: "Test Legend",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        supertypes: Supertypes::LEGENDARY,
        ..Face::EMPTY
    }],
    tokens: &[],
};

const fn card(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    }
}

/// A 2/2 with haste, `keywords` and `abilities`.
const fn body(keywords: Keywords, abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        keywords: Keywords::HASTE.union(keywords),
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static BEAR: CardDef = card("Test Bear", &[body(Keywords::NONE, &[])]);
static WOLF: CardDef = card("Test Wolf", &[body(Keywords::NONE, &[])]);
static OWL: CardDef = card("Test Owl", &[body(Keywords::NONE, &[])]);
/// "You may exert this creature as it attacks."
static EXERTER: CardDef = card(
    "Test Exerter",
    &[body(Keywords::NONE, &[Ability::exert(None)])],
);
static BANDER: CardDef = card("Test Bander", &[body(Keywords::BANDING, &[])]);

/// A free instant: "Destroy target creature."
static KILL: CardDef = card(
    "Test Kill",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A free sorcery: "Each player sacrifices a creature of their choice."
static EDICT: CardDef = card(
    "Test Edict",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sacrifice_chosen(
            Players::EachPlayer,
            Filter::Types(Types::CREATURE),
            1,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Sacrifice this artifact: Add one mana of any color. Activate only as an instant."
static PETAL: CardDef = card(
    "Test Petal",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::any_color(1),
        )
        .as_an_instant()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Sacrifice a creature: Add one mana of any color. Activate only as an instant."
static ALTAR: CardDef = card(
    "Test Altar",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
            ManaSet::any_color(1),
        )
        .as_an_instant()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A legendary creature costing {1}{W}.
static COMMANDER: CardDef = card(
    "Test Commander",
    &[Face {
        supertypes: Supertypes::LEGENDARY,
        cost: ManaCost::new(1, [1, 0, 0, 0, 0, 0]),
        ..body(Keywords::NONE, &[])
    }],
);

static SIEGE: CardDef = card(
    "Test Siege",
    &[Face::EMPTY
        .types(Types::BATTLE)
        .subtypes(Subtypes::of(&[Subtype::Siege]))
        .defense(3)],
);

/// "You may have this land enter tapped as a copy of any land card in a graveyard."
static MIMIC: CardDef = card(
    "Test Mimic",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::replacing(
            &Replacement::enter_tapped_as_copy_of_card(&Filter::Types(Types::LAND), None),
        )])],
);

/// "As this land enters, choose a color."
static GROVE: CardDef = card(
    "Test Grove",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::replacing(&Replacement::choose_as_enters(
            ChosenKind::Color,
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &LEGEND, &BEAR, &WOLF, &OWL, &EXERTER, &KILL, &EDICT, &PETAL, &ALTAR, &COMMANDER,
]);
static COPY_CARDS: CardTable = CardTable::new(&[&LAND, &MIMIC, &GROVE]);
static BAND_CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &WOLF, &BANDER]);
static SIEGE_CARDS: CardTable = CardTable::new(&[&LAND, &SIEGE]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (10, "Test Legend"),
    (4, "Test Bear"),
    (4, "Test Wolf"),
    (4, "Test Owl"),
    (4, "Test Exerter"),
    (2, "Test Kill"),
    (2, "Test Edict"),
    (2, "Test Petal"),
    (2, "Test Altar"),
];
const LANDS: &Decklist = &[(99, "Test Land")];
const LEADER: &Decklist = &[(1, "Test Commander")];
const BAND_DECK: &Decklist = &[
    (30, "Test Land"),
    (10, "Test Bear"),
    (10, "Test Wolf"),
    (10, "Test Bander"),
];

const COPY_DECK: &Decklist = &[(40, "Test Land"), (10, "Test Mimic"), (10, "Test Grove")];
const SIEGE_DECK: &Decklist = &[(50, "Test Land"), (10, "Test Siege")];

struct Table {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Table {
    /// A game of four at P0's postcombat main phase, P0 holding priority.
    fn new() -> Table {
        Table::at(TurnStep::PostcombatMain)
    }

    /// A game of four at `step` of P0's first turn.
    fn at(step: TurnStep) -> Table {
        Table::with(&CARDS, DECK, step)
    }

    fn with(cards: &'static CardTable, deck: &Decklist, step: TurnStep) -> Table {
        let sideboards: [&Decklist; 4] = [&[]; 4];
        let t = GameTable::for_seats(Format::CONSTRUCTED, cards, &[deck; 4], &sideboards).unwrap();
        Table::deal(t, step)
    }

    fn deal(t: GameTable, step: TurnStep) -> Table {
        let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, step);
        Table {
            t,
            s,
            x: Scratch::recording(),
        }
    }

    /// Puts two legendary permanents of one name onto the battlefield under `owner`, one of
    /// them tapped: the engine keeps one of two permanents that are alike without asking.
    fn put_legends(&mut self, owner: Seat) {
        self.put(owner, "Test Legend", 2, Zone::Battlefield);
        let last = *self.s.battlefield().last().unwrap();
        self.s.board().set_tapped(last, true);
    }

    /// Moves `count` cards named `name` from `owner`'s library to `zone`.
    fn put(&mut self, owner: Seat, name: &str, count: usize, zone: Zone) {
        let library = self.s.zone(ZoneKey::Of(owner, Zone::Library));
        let slots: Vec<_> = crate::fixture_slots(library)
            .filter(|&slot| self.s.definition_name(&self.t, slot) == name)
            .take(count)
            .collect();
        assert_eq!(slots.len(), count, "{count} of {name} in the library");
        for slot in slots {
            self.s.board().place(slot, zone).unwrap();
        }
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
    }

    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn answer_first(&mut self) {
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
    }

    /// Passes priority until a player is asked for `purpose`, and returns that decision.
    fn until(&mut self, purpose: Purpose) -> Decision<Large> {
        for _ in 0..100 {
            let d = self.decide();
            if d.prompt.purpose == purpose {
                return d;
            }
            assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
            self.answer_first();
        }
        panic!("nobody was asked for {purpose:?}");
    }

    fn concede(&mut self, player: Seat) {
        concede(&mut self.s, &self.t, &mut self.x, player);
    }

    /// Plays on into the second turn, which is P1's, with no decision for P0. A turn in which
    /// nobody has anything to do asks nothing, so the events say whose it was.
    fn reaches_the_next_turn(&mut self) {
        let mut turns = Vec::new();
        for _ in 0..100 {
            let d = self.decide();
            assert_ne!(d.player, Seat::P0, "a decision for the player who left");
            turns.extend(self.x.events.drain().filter_map(|e| match e {
                Event::StepBegins { turn, active, .. } => Some((turn, active)),
                _ => None,
            }));
            if let Some(&(_, active)) = turns.iter().find(|&&(turn, _)| turn == 2) {
                assert_eq!(active, Seat::P1);
                return;
            }
            self.answer_first();
        }
        panic!(
            "the next turn never began: {:?}, {:?}",
            self.s.turn(),
            self.s.pending()
        );
    }
}

/// CR 800.4j: the active player leaves as they are asked for a cleanup discard, before the
/// first one and between two. Their hand leaves with them, so nobody discards, and the turn
/// goes on to its end.
#[test]
fn the_active_player_leaves_during_their_cleanup_discard() {
    for discarded in 0..=1 {
        let mut g = Table::new();
        // Two different cards to choose between, or the engine discards without asking.
        g.put(Seat::P0, "Test Land", 2, Zone::Hand);
        g.put(Seat::P0, "Test Legend", 2, Zone::Hand);
        for _ in 0..discarded {
            g.until(Purpose::Cleanup);
            g.answer_first();
        }
        assert_eq!(g.until(Purpose::Cleanup).player, Seat::P0);
        g.concede(Seat::P0);
        g.reaches_the_next_turn();
    }
}

/// CR 704.5j: the active player leaves as they are asked which of two legendary permanents to
/// keep. Both leave with them, so nobody is asked, and the turn goes on to its end.
#[test]
fn a_player_leaves_during_their_legend_rule_choice() {
    let mut g = Table::new();
    g.put_legends(Seat::P0);
    assert_eq!(g.until(Purpose::LegendRule).player, Seat::P0);
    g.concede(Seat::P0);
    g.reaches_the_next_turn();
}

/// CR 704.5j: P0 has chosen which legendary permanent to keep when P1, asked next, leaves. P0's
/// choice stands: they keep one, and are not asked again.
#[test]
fn a_legend_rule_choice_stands_when_the_next_player_asked_leaves() {
    let mut g = Table::new();
    g.put_legends(Seat::P0);
    g.put_legends(Seat::P1);
    assert_eq!(g.until(Purpose::LegendRule).player, Seat::P0);
    g.answer_first();
    assert_eq!(g.until(Purpose::LegendRule).player, Seat::P1);
    g.concede(Seat::P1);
    assert_ne!(g.decide().prompt.purpose, Purpose::LegendRule);
    assert_eq!(g.s.battlefield().len(), 1, "P0 keeps one of their two");
}

/// The questions the tests below stop at.
impl Table {
    /// Answers decisions until `at` accepts the open one, and returns it. Each player acts
    /// when they can: they cast, activate, attack and block with the first option there is.
    fn reach(&mut self, at: impl Fn(&Pending<Large>, &Decision<Large>) -> bool) -> Decision<Large> {
        for _ in 0..100 {
            let d = self.decide();
            if at(self.s.pending(), &d) {
                return d;
            }
            let idle = matches!(d.candidates.option(Choice(0)), Some(Opt::Pass | Opt::Done));
            self.answer(u16::from(idle && d.len() > 1));
        }
        panic!("the question never came up: {:?}", self.s.pending());
    }

    fn answer(&mut self, c: u16) {
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(c));
    }

    /// Plays on into the next turn, with no decision for `left` and none without an answer.
    fn plays_on_without(&mut self, left: Seat) {
        for _ in 0..200 {
            let d = self.decide();
            assert!(!d.is_empty(), "{d:?}");
            assert_ne!(d.decider, left, "{d:?}");
            if self.s.turn().number() > 1 {
                return;
            }
            self.answer_first();
        }
        panic!("the next turn never began: {:?}", self.s.pending());
    }

    fn controls(&self, player: Seat) -> usize {
        (self.s.battlefield().iter())
            .filter(|&&slot| self.s.controller(slot) == player)
            .count()
    }
}

/// CR 800.4a: the caster of a spell leaves as they choose its target. The spell leaves with
/// them, and nothing is destroyed.
#[test]
fn the_caster_leaves_while_choosing_a_target() {
    let mut g = Table::new();
    g.put(Seat::P0, "Test Kill", 1, Zone::Hand);
    g.put(Seat::P1, "Test Bear", 1, Zone::Battlefield);
    g.put(Seat::P2, "Test Bear", 1, Zone::Battlefield);
    let d = g.reach(
        |p, _| matches!(p, Pending::Casting(c) if matches!(c.step, CastStep::Target { .. })),
    );
    assert_eq!(d.player, Seat::P0);
    g.concede(Seat::P0);
    assert!(g.s.stack().is_empty());
    assert_eq!((g.controls(Seat::P1), g.controls(Seat::P2)), (1, 1));
    g.plays_on_without(Seat::P0);
}

/// CR 800.4a: another player leaves as a spell's target is chosen. The question stays open
/// without their creature, and with no creature left the spell goes back to its owner's hand
/// (CR 601.2).
#[test]
fn another_player_leaves_while_a_target_is_chosen() {
    for others in 0..=2 {
        let mut g = Table::new();
        g.put(Seat::P0, "Test Kill", 1, Zone::Hand);
        g.put(Seat::P1, "Test Bear", 1, Zone::Battlefield);
        g.put(Seat::P1, "Test Wolf", 1, Zone::Battlefield);
        for name in ["Test Bear", "Test Wolf"].into_iter().take(others) {
            g.put(Seat::P2, name, 1, Zone::Battlefield);
        }
        let d = g.reach(|p, _| matches!(p, Pending::Casting(_)));
        assert_eq!(d.len(), 2 + others);
        g.concede(Seat::P1);
        if others == 0 {
            assert!(g.s.stack().is_empty());
            assert_eq!(g.s.zone(ZoneKey::Of(Seat::P0, Zone::Hand)).count(), 1);
        } else {
            assert!(matches!(g.s.pending(), Pending::Casting(_)));
            assert_eq!(g.s.stack().len(), 1);
        }
        g.plays_on_without(Seat::P1);
        assert_eq!(g.controls(Seat::P2), others.saturating_sub(1));
    }
}

/// P0 casts an edict, each player having two different creatures to choose between.
fn edict() -> Table {
    let mut g = Table::new();
    g.put(Seat::P0, "Test Edict", 1, Zone::Hand);
    for player in [Seat::P0, Seat::P1, Seat::P2, Seat::P3] {
        for name in ["Test Bear", "Test Wolf", "Test Owl"] {
            g.put(player, name, 1, Zone::Battlefield);
        }
    }
    g
}

/// CR 800.4a: the controller of a resolving spell leaves as they answer its question. The
/// spell is gone, so nobody sacrifices anything.
#[test]
fn the_controller_leaves_while_their_spell_resolves() {
    let mut g = edict();
    let d = g.reach(|p, _| matches!(p, Pending::Resolving(_)));
    assert_eq!(d.player, Seat::P0);
    g.concede(Seat::P0);
    assert!(g.s.stack().is_empty());
    g.plays_on_without(Seat::P0);
    for player in [Seat::P1, Seat::P2, Seat::P3] {
        assert_eq!(g.controls(player), 3);
    }
}

/// CR 800.4a: the third player asked by a resolving spell leaves. The first two are not asked
/// again, the fourth is asked next, and each remaining player loses the creature they chose.
#[test]
fn a_resolving_spells_answers_stand_when_another_player_leaves() {
    let mut g = edict();
    let asks = |player| {
        move |p: &Pending<Large>, d: &Decision<Large>| {
            matches!(p, Pending::Resolving(_)) && d.player == player
        }
    };
    let mut chosen = Vec::new();
    for player in [Seat::P0, Seat::P1] {
        let d = g.reach(asks(player));
        chosen.push(d.candidates.object(Choice(1)).expect("a creature"));
        g.answer(1);
    }
    g.reach(asks(Seat::P2));
    g.concede(Seat::P2);
    let d = g.decide();
    assert_eq!(d.player, Seat::P3, "{d:?}");
    chosen.push(d.candidates.object(Choice(1)).expect("a creature"));
    g.answer(1);
    g.decide();
    for player in [Seat::P0, Seat::P1, Seat::P3] {
        assert_eq!(g.controls(player), 2);
    }
    for slot in chosen {
        assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    }
    g.plays_on_without(Seat::P2);
}

/// CR 800.4j: the active player leaves as they choose what a creature attacks. Their creatures
/// leave, and the turn goes on. When the player it would attack first leaves instead, the
/// creature attacks one of the others.
#[test]
fn a_player_leaves_while_an_attack_target_is_chosen() {
    for leaver in [Seat::P0, Seat::P1] {
        let mut g = Table::at(TurnStep::BeginningOfCombat);
        g.put(Seat::P0, "Test Bear", 1, Zone::Battlefield);
        let d = g.reach(|_, d| d.kind == DecisionKind::AttackTarget);
        assert_eq!(d.len(), 3);
        g.concede(leaver);
        if leaver == Seat::P1 {
            let d = g.decide();
            assert_eq!((d.kind, d.len()), (DecisionKind::AttackTarget, 2));
            let options: Vec<_> = d.candidates.options().collect();
            assert!(!options.contains(&Opt::AttackPlayer(Seat::P1)));
        }
        g.plays_on_without(leaver);
    }
}

/// CR 800.4a: P2 leaves with P1 already gone, as P0 chooses what a creature attacks. It
/// attacks P3, the one player left to attack.
#[test]
fn a_creature_attacks_the_last_player_left() {
    let mut g = Table::at(TurnStep::BeginningOfCombat);
    g.put(Seat::P0, "Test Bear", 1, Zone::Battlefield);
    g.concede(Seat::P2);
    g.reach(|_, d| d.kind == DecisionKind::AttackTarget);
    g.concede(Seat::P1);
    let life = g.s.player(Seat::P3).life();
    g.plays_on_without(Seat::P1);
    assert_ne!(
        g.s.player(Seat::P3).life(),
        life,
        "the Bear dealt P3 damage"
    );
}

/// P0 attacks P1 with a Bear and a Wolf, and P1 has creatures to block with.
fn attack(cards: &'static CardTable, deck: &Decklist, blockers: [&str; 2]) -> Table {
    let mut g = Table::with(cards, deck, TurnStep::BeginningOfCombat);
    g.put(Seat::P0, "Test Bear", 1, Zone::Battlefield);
    g.put(Seat::P0, "Test Wolf", 1, Zone::Battlefield);
    for name in blockers {
        g.put(Seat::P1, name, 1, Zone::Battlefield);
    }
    g
}

/// CR 800.4a: the defending player leaves as they choose a blocker, or what it blocks. The
/// attacking player leaving instead takes the attackers along.
#[test]
fn a_player_leaves_while_blockers_are_declared() {
    for kind in [DecisionKind::Blocker, DecisionKind::BlockTarget] {
        for leaver in [Seat::P0, Seat::P1] {
            let mut g = attack(&CARDS, DECK, ["Test Bear", "Test Wolf"]);
            assert_eq!(g.reach(|_, d| d.kind == kind).player, Seat::P1);
            g.concede(leaver);
            let d = g.decide();
            assert!(
                !matches!(d.kind, DecisionKind::Blocker | DecisionKind::BlockTarget),
                "{d:?}"
            );
            g.plays_on_without(leaver);
        }
    }
}

/// CR 802.4: P1 leaves as they declare blockers, and P2, attacked too, declares next.
#[test]
fn the_next_defending_player_declares_blockers() {
    let mut g = attack(&CARDS, DECK, ["Test Bear", "Test Wolf"]);
    g.put(Seat::P2, "Test Owl", 1, Zone::Battlefield);
    g.reach(|_, d| d.kind == DecisionKind::AttackTarget);
    g.answer(0);
    g.reach(|_, d| d.kind == DecisionKind::AttackTarget);
    g.answer(1);
    assert_eq!(
        g.reach(|_, d| d.kind == DecisionKind::Blocker).player,
        Seat::P1
    );
    g.concede(Seat::P1);
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::Blocker, Seat::P2));
    g.plays_on_without(Seat::P1);
}

/// P1's two creatures both block the Bear, so P0 divides its damage.
fn double_block(g: &mut Table) {
    let mut first = None;
    while first.is_none_or(|(_, blocks)| blocks < 2) {
        let d = g.reach(|_, d| d.kind == DecisionKind::BlockTarget);
        let (attacker, blocks) =
            first.unwrap_or((d.candidates.object(Choice(0)).expect("an attacker"), 0));
        let place = (0..2)
            .find(|&i| d.candidates.object(Choice(i)) == Some(attacker))
            .expect("the attacker blocked first");
        g.answer(place);
        first = Some((attacker, blocks + 1));
    }
}

/// CR 800.4a: the player dividing an attacker's damage leaves, or the player whose creatures
/// block it does. No damage is left to divide.
#[test]
fn a_player_leaves_while_combat_damage_is_divided() {
    for leaver in [Seat::P0, Seat::P1] {
        let mut g = attack(&CARDS, DECK, ["Test Bear", "Test Wolf"]);
        double_block(&mut g);
        let d = g.reach(|p, _| matches!(p, Pending::CombatDamage { .. }));
        assert_eq!(d.player, Seat::P0);
        g.concede(leaver);
        assert_ne!(g.decide().kind, DecisionKind::DamageDivision);
        g.plays_on_without(leaver);
    }
}

/// CR 800.4a: the same in a combat with banding, whose damage is divided by exact amounts.
#[test]
fn a_player_leaves_while_exact_combat_damage_is_divided() {
    for leaver in [Seat::P0, Seat::P1] {
        let mut g = attack(&BAND_CARDS, BAND_DECK, ["Test Bander", "Test Wolf"]);
        double_block(&mut g);
        g.reach(|p, _| matches!(p, Pending::ExactCombatDamage(_)));
        g.concede(leaver);
        assert_ne!(g.decide().kind, DecisionKind::DamageDivision);
        g.plays_on_without(leaver);
    }
}

/// CR 701.43d: the active player leaves as they are asked whether to exert an attacker.
#[test]
fn the_active_player_leaves_while_asked_to_exert() {
    let mut g = Table::at(TurnStep::BeginningOfCombat);
    g.put(Seat::P0, "Test Exerter", 2, Zone::Battlefield);
    let d = g.reach(|p, _| matches!(p, Pending::Exert { .. }));
    assert_eq!(d.player, Seat::P0);
    g.concede(Seat::P0);
    g.plays_on_without(Seat::P0);
}

/// CR 605.3b: a player leaves as they choose the color of a mana ability, or what to
/// sacrifice for one. The ability is not activated.
#[test]
fn a_player_leaves_while_activating_a_mana_ability() {
    for source in ["Test Petal", "Test Altar"] {
        let mut g = Table::new();
        g.put(Seat::P0, source, 1, Zone::Battlefield);
        g.put(Seat::P0, "Test Bear", 1, Zone::Battlefield);
        g.put(Seat::P0, "Test Wolf", 1, Zone::Battlefield);
        let d = g.reach(|p, _| matches!(p, Pending::ManaColor { .. } | Pending::Outlet { .. }));
        assert_eq!(d.player, Seat::P0);
        g.concede(Seat::P0);
        assert_eq!(*g.s.pending(), Pending::None);
        g.plays_on_without(Seat::P0);
    }
}

/// CR 903.9a: a commander's owner leaves as they are asked whether to put it into the command
/// zone. Another player whose commander died with it is still asked.
#[test]
fn a_player_leaves_while_asked_about_their_commander() {
    let t = GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &[LANDS; 4], &[LEADER; 4], &[])
        .unwrap();
    for other in [false, true] {
        let mut g = Table::deal(t.clone(), TurnStep::PostcombatMain);
        let mut dying = vec![Seat::P0];
        dying.extend(other.then_some(Seat::P1));
        for player in dying {
            let commander = crate::fixture_slots(g.s.commanders_of(player))
                .next()
                .unwrap();
            g.s.board().place(commander, Zone::Battlefield).unwrap();
            g.s.board().place(commander, Zone::Graveyard).unwrap();
        }
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        let d = g.reach(|p, _| matches!(p, Pending::CommandZone { .. }));
        assert_eq!(d.player, Seat::P0);
        g.concede(Seat::P0);
        let d = g.decide();
        assert_eq!(d.prompt.purpose == Purpose::CommandZone, other, "{d:?}");
        assert_ne!(d.player, Seat::P0);
        g.plays_on_without(Seat::P0);
    }
}

/// A table where P0 is asked which opponent protects their Siege, which has no protector, and
/// the Siege.
fn unprotected_siege() -> (Table, <Large as Layout>::Slot) {
    let mut g = Table::with(&SIEGE_CARDS, SIEGE_DECK, TurnStep::PostcombatMain);
    g.put(Seat::P0, "Test Siege", 1, Zone::Battlefield);
    let siege = *g.s.battlefield().last().unwrap();
    g.s.board()
        .set_counters(siege, CounterKind::Defense, 3u8.into())
        .unwrap();
    let d = g.until(Purpose::ChoosePlayer);
    assert_eq!((d.player, d.len()), (Seat::P0, 3));
    (g, siege)
}

/// CR 704.5x: opponents leave as a Siege's controller is asked which of them protects it. The
/// controller is asked again among those left, and the last one left protects it unasked.
#[test]
fn an_opponent_leaves_while_a_protector_is_chosen() {
    let (mut g, siege) = unprotected_siege();
    g.concede(Seat::P1);
    let d = g.until(Purpose::ChoosePlayer);
    assert_eq!((d.player, d.len()), (Seat::P0, 2));
    g.concede(Seat::P2);
    assert_ne!(g.decide().prompt.purpose, Purpose::ChoosePlayer);
    assert_eq!(g.s.protector(siege), Some(Seat::P3));
}

/// CR 800.4a: a Siege leaves with its controller, who was being asked who protects it.
#[test]
fn a_player_leaves_while_choosing_a_protector() {
    let (mut g, _) = unprotected_siege();
    g.concede(Seat::P0);
    g.plays_on_without(Seat::P0);
}

/// P0 plays the mimic with a land card in their own graveyard and a grove in P1's, and is asked
/// what it copies.
fn mimic_played() -> Table {
    let mut g = Table::with(&COPY_CARDS, COPY_DECK, TurnStep::PrecombatMain);
    g.put(Seat::P0, "Test Mimic", 1, Zone::Hand);
    g.put(Seat::P0, "Test Land", 1, Zone::Graveyard);
    g.put(Seat::P1, "Test Grove", 1, Zone::Graveyard);
    let d = g.decide();
    let mimic = (0..d.len()).map(Choice::at).find(|&c| {
        matches!(d.candidates.option(c), Some(Opt::PlayLand(land))
            if g.s.definition_name(&g.t, land) == "Test Mimic")
    });
    g.choose(mimic.expect("the mimic to play"));
    let d = g.decide();
    assert_eq!(
        (d.player, d.prompt.purpose),
        (Seat::P0, Purpose::EnterAsCopy)
    );
    assert_eq!(d.len(), 3, "nothing, the land and the grove: {d:?}");
    g
}

impl Table {
    fn choose(&mut self, choice: Choice) {
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, choice);
    }

    /// Answers the open question with the land card named `name`.
    fn copies(&mut self, name: &str) {
        let d = self.decide();
        let card = (0..d.len()).map(Choice::at).find(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Object(land))
                if self.s.definition_name(&self.t, land) == name)
        });
        self.choose(card.expect("a card to copy"));
    }
}

/// CR 800.4a: the owner of a land card leaves with it while P0 is asked what the land they play
/// copies, or what the copy chooses as it enters. P0 is asked again, of the cards that are left.
#[test]
fn what_a_land_copies_is_asked_again_when_a_card_leaves_with_its_owner() {
    for chosen in [false, true] {
        let mut g = mimic_played();
        if chosen {
            g.copies("Test Grove");
            assert_eq!(g.decide().prompt.purpose, Purpose::Color, "the grove's own");
        }
        g.concede(Seat::P1);
        let d = g.decide();
        assert_eq!(
            (d.player, d.prompt.purpose),
            (Seat::P0, Purpose::EnterAsCopy)
        );
        assert_eq!(d.len(), 2, "nothing or the land: {d:?}");
        g.copies("Test Land");
        g.decide();
        let entered = *g.s.battlefield().last().unwrap();
        assert_eq!(
            g.s.copiable(entered).names(&g.t)[0],
            Some("Test Land"),
            "a copy"
        );
        assert!(g.s.object(entered).is_tapped());
    }
}

/// CR 800.4j: the player asked what the land they play copies leaves, and the land with them.
#[test]
fn a_player_leaves_as_the_land_they_play_asks_what_to_copy() {
    let mut g = mimic_played();
    g.concede(Seat::P0);
    g.reaches_the_next_turn();
    assert!(g.s.battlefield().is_empty());
}
