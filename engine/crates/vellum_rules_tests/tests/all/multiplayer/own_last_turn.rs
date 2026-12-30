//! "Creatures can't attack a player unless that player cast a spell or put a nontoken permanent
//! onto the battlefield during their last turn", with several players to attack: what counts,
//! whose it is, and which of a player's turns is their last.

use vellum_card::effect::build::{
    cards_in, carried_object, counter, create_attacking_tokens, create_tokens, delay_with_player,
    destroy, each_opponent, extra_turn, for_each_player, gain_life, put_onto_battlefield,
    return_to_battlefield, target_player, that_player, you,
};
use vellum_card::{
    Ability, Amount, CardDef, Comparison, Condition, Cost, Effect, Face, FaceIx, Filter, Governed,
    ManaCost, Objects, Players, PutOnto, RuleChange, Span, SpecIx, Tally, TargetSpec, Trigger,
    Types, When,
};
use vellum_kernel::format::Format;

use crate::LAND;
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Seat;
use crate::facade::reference::verify_all_paths;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, next,
};
use vellum_card::Castings;

type Slot = <Large as crate::facade::Layout>::Slot;

const fn did(tally: Tally) -> Condition {
    Condition::Compare(
        Amount::Tally(Players::DefendingPlayer, tally, Span::LastOwnTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )
}
static ACTED: Condition = Condition::Any(&[did(Tally::SpellsCast), did(Tally::PutNontoken)]);
static UNATTACKABLE: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::PlayerBeAttacked,
    when: When::Never,
};
static GROVE: CardDef = vellum_card::card(
    "Test Grove",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&UNATTACKABLE).only_if(&Condition::Not(&ACTED))])],
);

static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .cost(ManaCost::generic(0))
        .power_toughness(2, 2)],
);

static WALKER: CardDef = vellum_card::card(
    "Test Walker",
    &[Face {
        loyalty: Some(3),
        ..Face::EMPTY.types(Types::PLANESWALKER)
    }],
);

/// "You gain 1 life." It costs nothing.
static INSTANT: CardDef = vellum_card::card(
    "Test Free Instant",
    &[Face::EMPTY
        .types(Types::INSTANT)
        .cost(ManaCost::generic(0))
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

static A_SPELL: [TargetSpec; 1] = [TargetSpec::spell()];
static A_DEAD_CREATURE: [TargetSpec; 1] =
    [TargetSpec::graveyard_card(Filter::Types(Types::CREATURE))];
/// "Put target creature card from a graveyard onto the battlefield under its owner's control."
static TO_ITS_OWNER: PutOnto = PutOnto {
    under: Some(Players::OwnerOf(Objects::Target(SpecIx::new(0)))),
    ..vellum_card::effect::build::onto_battlefield(Objects::Target(SpecIx::new(0)))
};

static A_CREATURE: [TargetSpec; 1] = [TargetSpec::creature()];
static KILLED: Effect = destroy(Objects::Target(SpecIx::new(0)));
static AN_OPPONENT: [TargetSpec; 1] = [TargetSpec::opponent()];
/// "That player puts this card from its owner's graveyard onto the battlefield under their
/// control."
static THEY_RETURN: Effect = for_each_player(
    Players::ThatPlayer,
    &put_onto_battlefield(&vellum_card::effect::build::onto_battlefield_under(
        carried_object(),
        Players::ThatPlayer,
    )),
);
/// "When this creature dies, choose target opponent. That player puts this card from its owner's
/// graveyard onto the battlefield under their control at the beginning of the next end step."
static MOURNER: CardDef = vellum_card::card(
    "Test Mourner",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .cost(ManaCost::generic(0))
        .power_toughness(2, 2)
        .abilities(&[
            Ability::triggered(&Trigger::DIES)
                .target(&AN_OPPONENT[0])
                .effect(&delay_with_player(
                    1,
                    Objects::TriggeredOnIn(Zone::Graveyard),
                    target_player(),
                )),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&THEY_RETURN),
        ])],
);

static A_PLAYER: [TargetSpec; 1] = [TargetSpec::player()];
/// "Target player puts all creature cards from their library onto the battlefield."
static FROM_LIBRARY: PutOnto = vellum_card::effect::build::onto_battlefield_under(
    cards_in(
        Zone::Library,
        &target_player(),
        Filter::Types(Types::CREATURE),
    ),
    target_player(),
);

static A_BEAR: Effect = create_tokens(you(), &BEAR, 1);
static AGAIN: Effect = extra_turn(you());
static COUNTERED: Effect = counter(Objects::Target(SpecIx::new(0)));
static RETURNED: Effect = put_onto_battlefield(&TO_ITS_OWNER);
static FOUND: Effect = put_onto_battlefield(&FROM_LIBRARY);
const DEAD_CREATURES: Objects = cards_in(
    Zone::Graveyard,
    &Players::EachPlayer,
    Filter::Types(Types::CREATURE),
);
/// "Return all creature cards from all graveyards to the battlefield under their owners' control."
static ALL_RETURNED: Effect = return_to_battlefield(DEAD_CREATURES);
/// "Each player returns all creature cards from their graveyard to the battlefield."
static EACH_RETURNS: Effect = Effect::OwnersPut(&ALL_RETURNED);

/// One free ability of each kind the tests need.
static TOOLS: [Ability; 8] = [
    Ability::activated(Cost::NONE).effect(&A_BEAR),
    Ability::activated(Cost::NONE).effect(&AGAIN),
    Ability::activated(Cost::NONE)
        .targeting(&A_SPELL)
        .effect(&COUNTERED),
    Ability::activated(Cost::NONE)
        .targeting(&A_DEAD_CREATURE)
        .effect(&RETURNED),
    Ability::activated(Cost::NONE)
        .targeting(&A_PLAYER)
        .effect(&FOUND),
    Ability::activated(Cost::NONE).effect(&EACH_RETURNS),
    Ability::activated(Cost::NONE).effect(&ALL_RETURNED),
    Ability::activated(Cost::NONE)
        .targeting(&A_CREATURE)
        .effect(&KILLED),
];
static TOOLBOX: CardDef = CardDef {
    name: "Test Toolbox",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &TOOLS,
        ..Face::EMPTY
    }],
    tokens: &[&BEAR],
};
const TOKEN: u8 = 0;
const EXTRA_TURN: u8 = 1;
const COUNTER: u8 = 2;
const RETURN: u8 = 3;
const FIND: u8 = 4;
const EACH_RETURN: u8 = 5;
const ALL_RETURN: u8 = 6;
const KILL: u8 = 7;

const BEAR_AT_THEM: Effect = create_attacking_tokens(you(), &BEAR, 1, that_player());
const BEAR_AT_EACH: Effect = for_each_player(each_opponent(), &BEAR_AT_THEM);
/// "Whenever this creature attacks, for each opponent, create a Bear token that's attacking that
/// player."
static TRUMPETER: CardDef = CardDef {
    name: "Test Trumpeter",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(4),
        abilities: &[Ability::triggered(&Trigger::ATTACKS).effect(&BEAR_AT_EACH)],
        ..Face::EMPTY
    }],
    tokens: &[&BEAR],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND, &GROVE, &BEAR, &WALKER, &INSTANT, &TOOLBOX, &TRUMPETER, &MOURNER,
]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (1, "Test Grove"),
    (6, "Test Bear"),
    (1, "Test Walker"),
    (8, "Test Free Instant"),
    (1, "Test Toolbox"),
    (1, "Test Trumpeter"),
    (1, "Test Mourner"),
];

struct Table {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Table {
    /// Three seats before the first turn.
    fn dealt() -> Self {
        let none: &Decklist = &[];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &[DECK; 3], &[none; 3]).unwrap();
        let s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
        let x = Scratch::new();
        Self { t, s, x }
    }

    /// Three seats with empty hands at `active`'s first main phase, in the game's first turn. P0
    /// has the Grove, and each player has two creatures.
    fn at(active: Seat) -> Self {
        let mut g = Self::dealt();
        (g.s.board()).begin_at(1, active, TurnStep::PrecombatMain);
        for seat in [Seat::P0, Seat::P1, Seat::P2] {
            let held = g.s.zone(ZoneKey::Of(seat, Zone::Hand));
            for slot in crate::fixture_slots(held) {
                g.s.board().place(slot, Zone::Library).unwrap();
            }
            g.put(seat, "Test Bear", Zone::Battlefield);
            g.put(seat, "Test Bear", Zone::Battlefield);
        }
        g.put(Seat::P0, "Test Grove", Zone::Battlefield);
        g
    }

    /// Moves a card named `name` of `owner`'s from their library to `zone`, put there by nobody.
    fn put(&mut self, owner: Seat, name: &str, zone: Zone) -> Slot {
        let library = self.s.zone(ZoneKey::Of(owner, Zone::Library));
        let slot = (crate::fixture_slots(library))
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("a card of that name");
        self.s.board().place(slot, zone).unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    /// [`Table::put`] onto the battlefield as an effect does, so that a planeswalker enters with its
    /// loyalty.
    fn enter(&mut self, owner: Seat, name: &str) -> Slot {
        let slot = self.put(owner, name, Zone::Hand);
        let (events, to) = (&mut self.x.events, Zone::Battlefield);
        event::move_one(&mut self.s, &self.t, events, slot, to, Reason::Effect).unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn pick(&mut self, d: &Decision<Large>, opt: Opt<Large>) {
        let i = (0..d.len() as u16)
            .find(|&i| d.candidates.option(Choice(i)) == Some(opt))
            .unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(i));
    }

    /// Plays on, doing nothing, until `wanted` accepts a decision.
    fn play_until(&mut self, wanted: impl Fn(&Self, &Decision<Large>) -> bool) -> Decision<Large> {
        for _ in 0..500 {
            let d = self.decide();
            if wanted(self, &d) {
                return d;
            }
            let idle = match d.kind {
                DecisionKind::Priority => Opt::Pass,
                DecisionKind::Attacker | DecisionKind::Blocker => Opt::Done,
                _ => d.candidates.option(Choice(0)).unwrap(),
            };
            self.pick(&d, idle);
        }
        panic!("the decision never came");
    }

    /// Plays on until `player` has priority in the main phase of `active`'s turn.
    fn main_of(&mut self, active: Seat, player: Seat) -> Decision<Large> {
        self.play_until(|g, d| {
            d.kind == DecisionKind::Priority
                && d.player == player
                && g.s.turn().active() == active
                && g.s.turn().step() == TurnStep::PrecombatMain
        })
    }

    /// `player` casts `name` from their hand in `active`'s turn.
    fn cast(&mut self, active: Seat, player: Seat, name: &str) -> Slot {
        let slot = self.put(player, name, Zone::Hand);
        let d = self.main_of(active, player);
        let face = FaceIx::FRONT;
        let costs = Castings::NONE;
        self.pick(&d, Opt::Cast { slot, face, costs });
        slot
    }

    /// `player` activates the Toolbox's `ability` in their own turn. A lone target is chosen
    /// without asking.
    fn activate(&mut self, player: Seat, toolbox: Slot, ability: u8) {
        self.activate_in(player, player, toolbox, ability);
    }

    /// [`Table::activate`] in `active`'s turn.
    fn activate_in(&mut self, active: Seat, player: Seat, toolbox: Slot, ability: u8) {
        let d = self.main_of(active, player);
        let ability = ObjectAbility::own(ability);
        self.pick(
            &d,
            Opt::Activate {
                slot: toolbox,
                ability,
            },
        );
    }

    /// What a creature of `attacker`'s may attack in their next combat, which is not in this turn
    /// if it is over: empty if no creature can attack.
    fn attackable(&mut self, attacker: Seat) -> Vec<Opt<Large>> {
        let d = self.play_until(|g, d| {
            g.s.turn().active() == attacker
                && (d.kind == DecisionKind::Attacker
                    || g.s.turn().step() > TurnStep::DeclareAttackers)
        });
        if d.kind != DecisionKind::Attacker {
            return Vec::new();
        }
        verify_all_paths(&self.s, &self.t);
        let attack = (d.candidates.options())
            .find(|o| matches!(o, Opt::Attack { .. }))
            .expect("an attacker");
        self.pick(&d, attack);
        let aim = self.decide();
        if aim.kind == DecisionKind::AttackTarget {
            return aim.candidates.options().collect();
        }
        // One target is applied without asking.
        let Opt::Attack { slot, .. } = attack else {
            unreachable!()
        };
        vec![Opt::AttackPlayer(self.s.defending_player(slot).unwrap())]
    }
}

const P0: Opt<Large> = Opt::AttackPlayer(Seat::P0);
const P1: Opt<Large> = Opt::AttackPlayer(Seat::P1);
const P2: Opt<Large> = Opt::AttackPlayer(Seat::P2);

/// A player who has had no turn did nothing during it, so in the first turn nobody can be attacked.
/// A planeswalker still can: "Arboria doesn't stop creatures from attacking planeswalkers", as its
/// ruling says.
#[test]
fn a_player_with_no_last_turn_did_nothing_in_it() {
    let mut g = Table::at(Seat::P0);
    assert_eq!(g.attackable(Seat::P0), []);

    let mut g = Table::at(Seat::P0);
    let walker = g.enter(Seat::P1, "Test Walker");
    g.enter(Seat::P2, "Test Walker");
    let offered = g.attackable(Seat::P0);
    assert!(
        offered.contains(&Opt::Defender(Some(walker))),
        "{offered:?}"
    );
    assert!(
        !offered.contains(&P1) && !offered.contains(&P2),
        "{offered:?}"
    );
}

/// Each defending player is asked about their own last turn. P1 casts a spell in theirs, P2 does
/// nothing, and P0 may then attack P1 alone, though P2's turn came between. P1's next turn, in which
/// they do nothing, ends that.
#[test]
fn each_player_is_asked_about_their_own_last_turn() {
    let mut g = Table::at(Seat::P1);
    g.cast(Seat::P1, Seat::P1, "Test Free Instant");
    assert_eq!(g.attackable(Seat::P2), [P1]);
    assert_eq!(g.attackable(Seat::P0), [P1]);
    assert_eq!(g.attackable(Seat::P2), []);
}

/// During their own turn a player's last turn is still the one before it, and a spell cast in
/// another player's turn is in no turn of theirs.
#[test]
fn a_spell_cast_in_another_players_turn_does_not_count() {
    let mut g = Table::at(Seat::P0);
    g.cast(Seat::P0, Seat::P1, "Test Free Instant");
    assert_eq!(g.attackable(Seat::P2), []);
    g.cast(Seat::P0, Seat::P0, "Test Free Instant");
    assert_eq!(g.attackable(Seat::P1), [P0]);
}

/// CR 601.2i: "the spell becomes cast", and countering it later does not change that.
#[test]
fn a_countered_spell_was_cast() {
    let mut g = Table::at(Seat::P1);
    let toolbox = g.put(Seat::P1, "Test Toolbox", Zone::Battlefield);
    let bear = g.cast(Seat::P1, Seat::P1, "Test Bear");
    g.activate(Seat::P1, toolbox, COUNTER);
    assert_eq!(g.attackable(Seat::P2), [P1]);
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
}

/// A token is no nontoken permanent, and a land that its player plays is one.
#[test]
fn a_token_does_not_count_and_a_land_does() {
    let mut g = Table::at(Seat::P1);
    let toolbox = g.put(Seat::P1, "Test Toolbox", Zone::Battlefield);
    g.activate(Seat::P1, toolbox, TOKEN);
    assert_eq!(g.attackable(Seat::P2), []);

    let mut g = Table::at(Seat::P1);
    let land = g.put(Seat::P1, "Test Land", Zone::Hand);
    let d = g.main_of(Seat::P1, Seat::P1);
    g.pick(&d, Opt::PlayLand(land));
    assert_eq!(g.attackable(Seat::P2), [P1]);
}

/// The player who puts a permanent onto the battlefield is the one an effect has do so, whoever
/// controls it: P1 returns P2's creature under P2's control, and only P1 did something.
#[test]
fn a_permanent_counts_for_the_player_who_put_it_there() {
    let mut g = Table::at(Seat::P1);
    let toolbox = g.put(Seat::P1, "Test Toolbox", Zone::Battlefield);
    let bear = g.put(Seat::P2, "Test Bear", Zone::Graveyard);
    g.activate(Seat::P1, toolbox, RETURN);
    assert_eq!(g.attackable(Seat::P0), [P1]);
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
    assert_eq!(g.s.controller(bear), Seat::P2);
}

/// The player told to put a card onto the battlefield is the one who puts it there, though the
/// ability that says so is another player's: P0's creature dies, and P1 returns it in P1's turn.
#[test]
fn a_returned_card_counts_for_the_opponent_told_to_put_it_there() {
    let mut g = Table::at(Seat::P1);
    let toolbox = g.put(Seat::P0, "Test Toolbox", Zone::Battlefield);
    let mourner = g.put(Seat::P0, "Test Mourner", Zone::Battlefield);
    g.activate_in(Seat::P1, Seat::P0, toolbox, KILL);
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Target);
    let at_mourner = (0..d.len() as u16)
        .map(Choice)
        .find(|&c| d.candidates.object(c) == Some(mourner))
        .expect("the Mourner can be targeted");
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, at_mourner);
    let d = g.play_until(|_, d| d.kind == DecisionKind::Target);
    g.pick(&d, Opt::Player(Seat::P1));
    assert_eq!(g.attackable(Seat::P2), [P1]);
    assert_eq!(g.s.controller(mourner), Seat::P1);
}

/// A card that goes from a player's library to the battlefield under their control was put there by
/// them, as Chaos Warp's "they put it onto the battlefield" says, though another player's ability
/// told them to.
#[test]
fn a_card_from_a_library_counts_for_its_owner() {
    let mut g = Table::at(Seat::P1);
    let toolbox = g.put(Seat::P2, "Test Toolbox", Zone::Battlefield);
    g.activate_in(Seat::P1, Seat::P2, toolbox, FIND);
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Target);
    let at_p1 = (d.candidates.options())
        .find(|o| matches!(o, Opt::Player(Seat::P1)))
        .expect("P1 can be targeted");
    g.pick(&d, at_p1);
    assert_eq!(g.attackable(Seat::P2), [P1]);
}

/// P1 has creature cards return, and the next player attacks. Where each player returns their own,
/// P0 did something in P0's turn; where P1 returns everyone's, only P1 did, in whichever turn.
#[test]
fn each_player_returning_their_own_counts_for_each_of_them() {
    for (active, ability, attacker, expected) in [
        (Seat::P0, EACH_RETURN, Seat::P1, &[P0] as &[Opt<Large>]),
        (Seat::P0, ALL_RETURN, Seat::P1, &[]),
        (Seat::P1, ALL_RETURN, Seat::P2, &[P1]),
    ] {
        let mut g = Table::at(active);
        let toolbox = g.put(Seat::P1, "Test Toolbox", Zone::Battlefield);
        let bears = [Seat::P0, Seat::P1].map(|seat| g.put(seat, "Test Bear", Zone::Graveyard));
        g.activate_in(active, Seat::P1, toolbox, ability);
        let attackable = g.attackable(attacker);
        assert_eq!(
            attackable, expected,
            "ability {ability} in {active:?}'s turn"
        );
        for bear in bears {
            assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
        }
    }
}

/// A permanent a player begins the game with was put there in no turn, so nobody can attack them for
/// it in the first turn.
#[test]
fn a_permanent_put_before_the_first_turn_does_not_count() {
    let mut g = Table::dealt();
    assert_eq!(g.s.turn().number(), 0);
    let seats = [Seat::P0, Seat::P1, Seat::P2];
    for seat in seats {
        g.enter(seat, "Test Bear");
    }
    g.s.begin_turn(&g.t).unwrap();
    for seat in seats {
        let put = (g.s).tallied(&g.t, Tally::PutNontoken, Span::LastOwnTurn, seat);
        assert_eq!(put, 0, "{seat:?}");
    }
}

/// An extra turn is that player's last turn once it ends, so what they did in the turn before it no
/// longer counts.
#[test]
fn an_idle_extra_turn_is_the_last_turn() {
    for extra in [false, true] {
        let mut g = Table::at(Seat::P1);
        let toolbox = g.put(Seat::P1, "Test Toolbox", Zone::Battlefield);
        g.cast(Seat::P1, Seat::P1, "Test Free Instant");
        if extra {
            g.activate(Seat::P1, toolbox, EXTRA_TURN);
        }
        let expected: &[Opt<Large>] = if extra { &[] } else { &[P1] };
        assert_eq!(g.attackable(Seat::P2), expected, "extra turn: {extra}");
    }
}

/// CR 508.4c: "A creature that's put onto the battlefield attacking or that is stated to be
/// attacking isn't affected by requirements or restrictions that apply to the declaration of
/// attackers." P0 can attack only P1, and a token enters attacking P2 as well.
#[test]
fn a_creature_that_enters_attacking_ignores_the_ban() {
    let mut g = Table::at(Seat::P1);
    g.cast(Seat::P1, Seat::P1, "Test Free Instant");
    let trumpeter = g.put(Seat::P0, "Test Trumpeter", Zone::Battlefield);
    let attacker = |g: &Table, d: &Decision<Large>| {
        d.kind == DecisionKind::Attacker && g.s.turn().active() == Seat::P0
    };
    let d = g.play_until(attacker);
    g.pick(&d, Opt::attack(trumpeter));
    assert_eq!(g.decide().kind, DecisionKind::Attacker);
    assert_eq!(g.s.defending_player(trumpeter), Some(Seat::P1));
    let d = g.play_until(|_, d| d.kind == DecisionKind::Blocker && d.player == Seat::P2);
    assert_eq!(d.player, Seat::P2, "a token attacks P2");
}
