//! Combat with the attack multiple players option (CR 802): each attacker attacks a defending
//! player of its own, each defending player declares blockers in turn order from the active
//! player and blocks only the creatures attacking them, "defending player" in an attacker's
//! ability is the player it attacks, and goad keeps the players a goaded creature may attack
//! apart. P0 is the active player in every game.

use vellum_card::effect::build::{
    change_rule, create_attacking_tokens, each_opponent, for_each_player, permanents, that_player,
    you,
};
use vellum_card::{
    Amount, Duration, Effect, Filter, Governed, Players, RuleChange, SpecIx, Trigger, When,
};

use crate::LAND;
use crate::facade::card::{Ability, CardDef, Cost, Face, Objects, TargetSpec, Types};
use crate::facade::game::Game;
use crate::facade::ids::Seat;
use crate::facade::resolution::Resolution;
use crate::facade::state::{
    AbilityRef, AttackTarget, StackEntry, StackItem, Target, TurnStep, Zone, ZoneKey,
};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, next,
};
use vellum_card::FaceAbility;
use vellum_card::FaceIx;
use vellum_kernel::Number as _;
use vellum_kernel::format::Format;

mod any_attacker;
mod assigned_by_defender;
mod attack_chooser;
mod attacked_permanent;
mod attacker_chooses;
mod barred;
mod by_opponent;
mod chooser;
mod chosen_attackers;
mod chosen_or_alone;
mod crowded;
mod defending;
mod enchanted;
mod hosted;
mod if_this_attacks;
mod left_right;
mod myriad;
mod nearest_and_walkers;
mod obligations;
mod one_attacker;
mod promised;
mod protected_kind;
mod reassigned;
mod reselected;
mod revealed_defender;
mod sectors;
mod taunted;
mod taxed_blocks;
mod toll;

type Slot = <Large as crate::facade::Layout>::Slot;

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever this creature attacks, defending player loses 1 life."
static RAIDER: CardDef = CardDef {
    name: "Test Raider",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        // No combat damage, so the life lost is the trigger's alone.
        power: Some(0),
        toughness: Some(1),
        abilities: &[
            Ability::triggered(&Trigger::ATTACKS).effect(&Effect::LoseLife {
                player: Players::DefendingPlayer,
                amount: Amount::Fixed(1),
            }),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static ANY_CREATURE: [TargetSpec; 1] = [TargetSpec::creature()];
static GOAD_TARGET: Effect = Effect::Goad(Objects::Target(SpecIx::new(0)));
/// "{0}: Goad target creature."
static GOAD: Ability = Ability::activated(Cost::NONE)
    .targeting(&ANY_CREATURE)
    .effect(&GOAD_TARGET);

static GOADER: CardDef = CardDef {
    name: "Test Goader",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[GOAD],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Until your next turn, each creature attacks each combat if able and attacks a player other
/// than you if able."
static ATTACKS_OTHERS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttacksOthersIfAble(permanents(Filter::Types(Types::CREATURE))),
    when: When::AsUsual,
};
static RIOTOUS: Effect = change_rule(&ATTACKS_OTHERS, Duration::UntilYourNextTurn);
/// "{0}: Until your next turn, each creature attacks ..."
static INCITE: Ability = Ability::activated(Cost::NONE).effect(&RIOTOUS);

static INCITER: CardDef = vellum_card::card(
    "Test Inciter",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[INCITE],
        ..Face::EMPTY
    }],
);

static HUMAN: CardDef = CardDef {
    name: "Test Human",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Adeline's trigger: "for each opponent, create a 1/1 white Human creature token that's
/// tapped and attacking that player or a planeswalker they control."
const HUMAN_FOR_EACH_OPPONENT: Effect = for_each_player(each_opponent(), &HUMAN_ATTACKING_THEM);
const HUMAN_ATTACKING_THEM: Effect = create_attacking_tokens(you(), &HUMAN, 1, that_player());

/// "Whenever you attack, for each opponent, create a Human tapped and attacking that player or
/// a planeswalker they control."
static BANNER: CardDef = CardDef {
    name: "Test Banner",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(4),
        abilities: &[
            Ability::triggered(&Trigger::attack(Players::You)).effect(&HUMAN_FOR_EACH_OPPONENT)
        ],
        ..Face::EMPTY
    }],
    tokens: &[&HUMAN],
};

static WALKER: CardDef = CardDef {
    name: "Test Walker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BATTLE: CardDef = vellum_card::card(
    "Test Battle",
    &[Face::EMPTY.types(Types::BATTLE).defense(4)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &RAIDER,
    &GOADER,
    &INCITER,
    &BANNER,
    &WALKER,
    &BATTLE,
    &HUMAN,
    &attacked_permanent::LURE,
    &attacked_permanent::TRUCE,
    &barred::WARDER,
    &barred::HEDGE,
    &barred::REFUGE,
    &barred::CHARM,
    &barred::TOLL,
    &barred::BANDER,
    &barred::SERPENT,
    &barred::ISLE,
    &barred::EXILE,
    &by_opponent::ASSESSOR,
    &by_opponent::GLUTTON,
    &crowded::GATE,
    &crowded::SIREN,
    &crowded::FLUNKY,
    &crowded::HERMIT,
    &crowded::SHY,
    &chooser::CHIEF,
    &taxed_blocks::TAXER,
    &taxed_blocks::LURE,
    &chooser::USHER,
    &chooser::FAINT,
    &chooser::WARDEN,
    &defending::SPY,
    &defending::BRAWLER,
    &defending::HERALD,
    &defending::STINGER,
    &defending::LONER,
    &hosted::ENEMY,
    &myriad::DOUBLER,
    &myriad::LEGION,
    &myriad::TOOLBOX,
    &myriad::kept::KEEPER,
    &myriad::kept::FEEDER,
    &myriad::kept::ALTAR,
    &any_attacker::MUSTER,
    &one_attacker::TROVE,
    &one_attacker::NARROWS,
    &reselected::TACTICIAN,
    &reselected::HUNTER,
    &reassigned::GENERAL,
    &reassigned::SENTINEL,
    &reassigned::MATE,
    &reassigned::BAT,
    &reassigned::BRUTE,
    &reassigned::GUARD,
    &attack_chooser::WARLORD,
    &attack_chooser::PAYER,
    &attack_chooser::RELIC,
    &toll::CURFEW,
    &toll::WEB,
    &chosen_attackers::PROPHET,
    &if_this_attacks::LEADER,
    &taunted::TAUNTER,
    &taunted::FEUD,
    &taunted::SQUAD,
    &taunted::FOLLOWER,
    &obligations::BOND,
    &obligations::PROD,
    &obligations::BELL,
    &promised::OATH,
    &promised::DUELIST,
    &promised::LEDGER,
    &sectors::SCULPTOR,
    &sectors::HORN,
    &left_right::RIVER,
    &left_right::KITE,
    &left_right::LIFTER,
    &left_right::GROUNDER,
    &protected_kind::SENTRY,
    &protected_kind::JACE,
    &nearest_and_walkers::KEEPER,
    &nearest_and_walkers::LEFT_WALL,
    &nearest_and_walkers::RIGHT_WALL,
    &enchanted::NEMESIS,
    &enchanted::MENTOR,
    &enchanted::BOND,
    &enchanted::SCAPEGOAT,
]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (1, "Test Goader"),
    (1, "Test Inciter"),
    (1, "Test Banner"),
    (1, "Test Walker"),
    (1, "Test Battle"),
    (1, "Test Warder"),
    (1, "Test Hedge"),
    (1, "Test Refuge"),
    (1, "Test Charm"),
    (1, "Test Toll"),
    (1, "Test Bander"),
    (1, "Test Serpent"),
    (2, "Test Isle"),
    (1, "Test Exile"),
    (1, "Test Chief"),
    (1, "Test Taxer"),
    (1, "Test Bait"),
    (1, "Test Usher"),
    (1, "Test Faint"),
    (2, "Test Warden"),
    (2, "Test Spy"),
    (1, "Test Brawler"),
    (1, "Test Herald"),
    (1, "Test Stinger"),
    (1, "Test Loner"),
    (2, "Test Enemy"),
    (2, "Test Trove"),
    (1, "Test Narrows"),
    (2, "Test Lure"),
    (1, "Test Nemesis"),
    (1, "Test Mentor"),
    (2, "Test Bond"),
];

/// What the games of [`attack_chooser`], [`toll`] and [`if_this_attacks`] hold.
const CHOSEN_DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (2, "Test Warden"),
    (2, "Test Trove"),
    (1, "Test Narrows"),
    (1, "Test Toll"),
    (1, "Test Warlord"),
    (1, "Test Payer"),
    (1, "Test Relic"),
    (2, "Test Bander"),
    (2, "Test Curfew"),
    (2, "Test Leader"),
];

struct Pod {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

/// Checks which attacker choices are offered. Slot order comes from the shuffled deck.
#[track_caller]
fn assert_attack_choices(d: &Decision<Large>, expected: &[Opt<Large>]) {
    let offered: Vec<_> = d.candidates.options().collect();
    assert!(
        offered.len() == expected.len() && expected.iter().all(|option| offered.contains(option)),
        "expected attacker choices {expected:?}, got {offered:?}"
    );
}

/// A game of `seats` seats at P0's first precombat main phase, P0 holding priority.
fn pod(seats: usize) -> Pod {
    pod_from(seats, Seat::P0)
}

/// A game of `seats` seats at `active`'s first precombat main phase, `active` holding
/// priority.
fn pod_from(seats: usize, active: Seat) -> Pod {
    pod_with(DECK, seats, active)
}

/// [`pod_from`] with a deck of `deck` for each seat.
fn pod_with(deck: &'static Decklist, seats: usize, active: Seat) -> Pod {
    pod_of(&CARDS, deck, seats, active)
}

/// [`pod_with`] with the cards of `cards`.
fn pod_of(cards: &'static CardTable, deck: &'static Decklist, seats: usize, active: Seat) -> Pod {
    let decks = vec![deck; seats];
    let sideboards: Vec<&Decklist> = vec![&[]; seats];
    let t = GameTable::for_seats(Format::CONSTRUCTED, cards, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
    s.board().begin_at(1, active, TurnStep::PrecombatMain);
    Pod {
        t,
        s,
        x: Scratch::new(),
    }
}

impl Pod {
    /// Puts a card named `name` of `owner`'s onto the battlefield from their library or hand.
    fn put(&mut self, owner: Seat, name: &str) -> Slot {
        let cards = self.s.zone(ZoneKey::Of(owner, Zone::Library))
            | self.s.zone(ZoneKey::Of(owner, Zone::Hand));
        let slot = (crate::fixture_slots(cards))
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("a card of that name");
        self.s.board().place(slot, Zone::Battlefield).unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    /// Puts a card named `name` of `owner`'s onto the battlefield as an effect does, so that
    /// it enters with the counters its type gives it (a planeswalker's loyalty).
    fn enter(&mut self, owner: Seat, name: &str) -> Slot {
        let cards = self.s.zone(ZoneKey::Of(owner, Zone::Library))
            | self.s.zone(ZoneKey::Of(owner, Zone::Hand));
        let slot = (crate::fixture_slots(cards))
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("a card of that name");
        let events = &mut self.x.events;
        let entered = crate::facade::replacement::event::move_one(
            &mut self.s,
            &self.t,
            events,
            slot,
            Zone::Battlefield,
            crate::facade::replacement::event::Reason::Effect,
        );
        entered.unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    /// Passes priority until a decision of `kind`.
    fn pass_until(&mut self, kind: DecisionKind) -> Decision<Large> {
        loop {
            let d = self.decide();
            if d.kind == kind {
                return d;
            }
            assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
            self.pick(&d, Opt::Pass);
        }
    }

    /// Answers `d` with the option `opt`.
    fn pick(&mut self, d: &Decision<Large>, opt: Opt<Large>) {
        let i = (0..d.len() as u16)
            .find(|&i| d.candidates.option(Choice(i)) == Some(opt))
            .unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(i));
    }

    /// Declares each of `attacks`, a creature and the player it attacks, then finishes the
    /// declaration if it is still open: with no creature left to declare, the engine finishes
    /// it without asking.
    fn attack(&mut self, attacks: &[(Slot, Seat)]) {
        let mut d = self.pass_until(DecisionKind::Attacker);
        for &(creature, player) in attacks {
            assert_eq!(d.kind, DecisionKind::Attacker);
            self.pick(&d, Opt::attack(creature));
            let aim = self.decide();
            assert_eq!(aim.kind, DecisionKind::AttackTarget);
            self.pick(&aim, Opt::AttackPlayer(player));
            assert_eq!(self.s.defending_player(creature), Some(player));
            d = self.decide();
        }
        if d.kind == DecisionKind::Attacker {
            self.pick(&d, Opt::Done);
        }
    }

    /// Resolves the activated ability `ability` of `source`, controlled by its owner, with
    /// `target`, if any, its one object target.
    fn resolve(&mut self, source: Slot, ability: &'static Ability, target: Option<Slot>) {
        let target = target.map(|slot| Target::object(SpecIx::new(0), self.s.object_ref(slot)));
        self.resolve_with(source, ability, target);
    }

    /// [`Pod::resolve`] with `target`, which may be a player.
    fn resolve_at(&mut self, source: Slot, ability: &'static Ability, target: Target<Large>) {
        self.resolve_with(source, ability, Some(target));
    }

    fn resolve_with(
        &mut self,
        source: Slot,
        ability: &'static Ability,
        targets: impl IntoIterator<Item = Target<Large>>,
    ) {
        let source = self.s.object_ref(source);
        let mut entry = StackEntry::<Large>::new(StackItem::Activated {
            of: AbilityRef {
                source: Some(source),
                card: self.s.copiable(source.slot).record(&self.t).0,
                face: FaceIx::default(),
                ability: FaceAbility::own(0),
                controller: self.s.object(source.slot).owner().unwrap().into(),
            },
            modes: vellum_card::ModePicks::default(),
            paid: None,
        });
        for target in targets {
            entry.targets.push(target);
        }
        let legal = crate::facade::stack::resolve::legal_targets(&self.s, &self.t, &entry, ability);
        let mut resolution = Resolution::new(entry, ability, legal, None);
        let mut game = Game::new(&mut self.s, &self.t, &mut self.x.events);
        let flow = crate::facade::interpret::resolve(&mut game, &mut resolution);
        assert!(resolution.question.is_none());
        assert_eq!(crate::facade::interpret::finish(&mut game, flow), Ok(false));
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
    }
}

/// CR 802.3: each attacker attacks a defending player of its own, chosen from every defending
/// player. In a game of four and in a game of six.
#[test]
fn two_attackers_attack_two_different_players() {
    for seats in [4, 6] {
        let mut g = pod(seats);
        let first = g.put(Seat::P0, "Test Bear");
        let second = g.put(Seat::P0, "Test Bear");
        let last = Seat::ALL[seats - 1];
        let mut d = g.pass_until(DecisionKind::Attacker);
        g.pick(&d, Opt::attack(first));
        let aim = g.decide();
        let offered: Vec<_> = aim.candidates.options().collect();
        let players: Vec<_> = (1..seats)
            .map(|i| Opt::AttackPlayer(Seat::ALL[i]))
            .collect();
        assert_eq!(offered, players, "every defending player, in turn order");
        g.pick(&aim, Opt::AttackPlayer(Seat::P1));
        d = g.decide();
        // Declaring every interchangeable attacker in one pick needs a single target.
        assert!(
            !d.candidates
                .options()
                .any(|o| matches!(o, Opt::AttackAll(_)))
        );
        g.pick(&d, Opt::attack(second));
        let aim = g.decide();
        g.pick(&aim, Opt::AttackPlayer(last));
        assert_eq!(
            g.s.object(first).attack_target(),
            Some(AttackTarget::Player(Seat::P1))
        );
        assert_eq!(
            g.s.object(second).attack_target(),
            Some(AttackTarget::Player(last))
        );
        assert_eq!(g.s.defending_player(second), Some(last), "{seats} seats");
    }
}

/// CR 802.4: the defending players being attacked declare blockers one after another in turn
/// order from the active player, and each blocks only with their own creatures and only the
/// creatures attacking them (CR 802.4a). P2, who is not attacked, is not asked.
#[test]
fn each_defending_player_blocks_only_their_attackers_in_turn_order() {
    let mut g = pod(4);
    let at_p3 = g.put(Seat::P0, "Test Bear");
    let at_p1 = g.put(Seat::P0, "Test Bear");
    let p1_bear = g.put(Seat::P1, "Test Bear");
    let p2_bear = g.put(Seat::P2, "Test Bear");
    let p3_bear = g.put(Seat::P3, "Test Bear");
    // A second creature keeps P3's declaration open after the first block, so the test can
    // look at the blocks before combat damage.
    let p3_second = g.put(Seat::P3, "Test Bear");
    g.attack(&[(at_p3, Seat::P3), (at_p1, Seat::P1)]);

    let d = g.pass_until(DecisionKind::Blocker);
    assert_eq!(d.player, Seat::P1);
    let blockers: Vec<_> = d.candidates.options().collect();
    assert_eq!(blockers, [Opt::Done, Opt::Block(p1_bear)]);
    // Only the creature attacking P1 can be blocked, so the engine applies that block without
    // asking, and with no creature left to block with, finishes P1's declaration.
    g.pick(&d, Opt::Block(p1_bear));
    let d = g.decide();
    assert!(g.s.object(p1_bear).blocks(at_p1));
    assert_eq!(d.kind, DecisionKind::Blocker);
    assert_eq!(d.player, Seat::P3, "P2 is not attacked");
    let blockers: Vec<_> = d.candidates.options().collect();
    assert_eq!(blockers, [Opt::Done, Opt::Block(p3_bear)]);
    g.pick(&d, Opt::Block(p3_bear));
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::Blocker, Seat::P3));
    let blockers: Vec<_> = d.candidates.options().collect();
    assert_eq!(blockers, [Opt::Done, Opt::Block(p3_second)]);
    assert!(g.s.object(p1_bear).blocks(at_p1));
    assert!(g.s.object(p3_bear).blocks(at_p3));
    assert!(!g.s.object(p2_bear).is_blocking());
}

/// CR 802.2a: "defending player" in an ability of an attacking creature is the player that
/// creature attacks. P1 is active, and its Raider attacks P0, the last defending player in turn
/// order, not the first, P2.
#[test]
fn defending_player_in_an_attack_trigger_is_the_player_attacked() {
    let mut g = pod_from(4, Seat::P1);
    let raider = g.put(Seat::P1, "Test Raider");
    let life = |g: &Pod| -> Vec<i64> {
        (Seat::ALL[..4].iter())
            .map(|&p| g.s.player(p).life().to_i64())
            .collect()
    };
    let before = life(&g);
    g.attack(&[(raider, Seat::P0)]);
    // Everyone passes until the trigger has resolved.
    while life(&g) == before {
        assert_eq!(g.s.turn().number(), 1, "the trigger resolved this turn");
        let d = g.decide();
        assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
        g.pick(&d, Opt::Pass);
    }
    for (i, &p) in Seat::ALL[..4].iter().enumerate() {
        let lost = i64::from(p == Seat::P0);
        assert_eq!(
            g.s.player(p).life().to_i64(),
            before[i] - lost,
            "{p:?} loses {lost}"
        );
    }
}

/// The players P2's bear may attack in a game of four in which P2 is active, after `require`
/// makes the bear attack.
fn aims_of_a_required_bear(require: impl Fn(&mut Pod, Slot)) -> Vec<Opt<Large>> {
    let mut g = pod_from(4, Seat::P2);
    let bear = g.put(Seat::P2, "Test Bear");
    // A second creature that can attack keeps the declaration open after the bear's target is
    // chosen.
    g.put(Seat::P2, "Test Raider");
    require(&mut g, bear);
    // The bear attacks if able, so the engine may declare it without asking.
    let mut d = g.decide();
    while d.kind == DecisionKind::Priority {
        g.pick(&d, Opt::Pass);
        d = g.decide();
    }
    if d.kind == DecisionKind::Attacker {
        g.pick(&d, Opt::attack(bear));
    }
    match g.decide() {
        aim if aim.kind == DecisionKind::AttackTarget => aim.candidates.options().collect(),
        // One player left is applied without asking.
        _ => vec![Opt::AttackPlayer(
            g.s.defending_player(bear).expect("attacking a player"),
        )],
    }
}

/// Two sets of players who each make the bear attack a player other than them if able, and
/// the players left for it to attack. P2 is active, so the defending players in turn order are
/// P3, P0 and P1.
const REQUIRED_BY: [(&[Seat], &[Seat]); 2] = [
    (&[Seat::P1], &[Seat::P3, Seat::P0]),
    (&[Seat::P0, Seat::P1], &[Seat::P3]),
];

/// CR 701.15b with CR 802.3a: a goaded creature attacks a player other than each goader if
/// able, so of three defending players it may attack the two who didn't goad it, and only the
/// one left once a second player goads it too.
#[test]
fn a_goaded_creature_attacks_a_player_other_than_its_goaders() {
    for (goaders, expected) in REQUIRED_BY {
        let offered = aims_of_a_required_bear(|g, bear| {
            for &goader in goaders {
                let source = g.put(goader, "Test Goader");
                g.resolve(source, &GOAD, Some(bear));
            }
        });
        let expected: Vec<_> = expected.iter().map(|&p| Opt::AttackPlayer(p)).collect();
        assert_eq!(offered, expected, "goaded by {goaders:?}");
    }
}

/// CR 508.1d with CR 802.3a: an effect that has each creature attack a player other than its
/// controller if able leaves the same players to attack as goad does.
#[test]
fn each_creature_attacks_a_player_other_than_the_effects_controllers() {
    for (inciters, expected) in REQUIRED_BY {
        let offered = aims_of_a_required_bear(|g, _| {
            for &inciter in inciters {
                let source = g.put(inciter, "Test Inciter");
                g.resolve(source, &INCITE, None);
            }
        });
        let expected: Vec<_> = expected.iter().map(|&p| Opt::AttackPlayer(p)).collect();
        assert_eq!(offered, expected, "required by {inciters:?}");
    }
}

/// CR 508.4 and CR 506.2: a token created attacking "that player or a planeswalker they
/// control" cannot attack a battle, even one that player protects. Only the token
/// attacking P2 has a choice between that player and their planeswalker.
#[test]
fn a_token_created_attacking_one_opponent_can_attack_only_them_or_their_planeswalker() {
    let mut g = pod(4);
    let banner = g.put(Seat::P0, "Test Banner");
    let walker = g.enter(Seat::P2, "Test Walker");
    g.enter(Seat::P2, "Test Battle");
    // The players being attacked are the defending players a token may attack.
    let bear_at_p2 = g.put(Seat::P0, "Test Bear");
    let bear_at_p3 = g.put(Seat::P0, "Test Bear");
    let mut d = g.pass_until(DecisionKind::Attacker);
    for (creature, player) in [
        (banner, Seat::P1),
        (bear_at_p2, Seat::P2),
        (bear_at_p3, Seat::P3),
    ] {
        g.pick(&d, Opt::attack(creature));
        let aim = g.decide();
        g.pick(&aim, Opt::AttackPlayer(player));
        d = g.decide();
    }
    // Finish the declaration if it is still open, then pass priority until Adeline's trigger
    // resolves and asks where the first token that has a choice attacks.
    if d.kind == DecisionKind::Attacker {
        g.pick(&d, Opt::Done);
        d = g.decide();
    }
    let mut passes = 0;
    while d.kind != DecisionKind::AttackTarget {
        assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
        passes += 1;
        assert!(passes < 20, "no token was aimed");
        g.pick(&d, Opt::Pass);
        d = g.decide();
    }
    let aim = d;
    let offered: Vec<_> = aim.candidates.options().collect();
    assert_eq!(
        offered,
        [Opt::AttackPlayer(Seat::P2), Opt::Defender(Some(walker))]
    );
    g.pick(&aim, Opt::AttackPlayer(Seat::P2));
    // P3's token is offered only P3, so nothing more is asked about the tokens.
    let d = g.decide();
    assert_ne!(d.kind, DecisionKind::AttackTarget, "{d:?}");
    let humans = crate::fixture_slots(g.s.zone(ZoneKey::Of(Seat::P0, Zone::Battlefield)))
        .filter(|&slot| g.s.definition_name(&g.t, slot) == "Test Human")
        .count();
    assert_eq!(humans, 3, "one token for each opponent");
}
