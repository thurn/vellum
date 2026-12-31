//! How a created token arrives ([`vellum_card::Arrival`]): tapped, attacking, or with counters,
//! under the player who creates it. Tokens created "for each creature exiled this way" go to the
//! player who controlled each, in one event.

use vellum_card::effect::build::{
    create_attacking_tokens, create_copies_arriving, create_copies_blocking, create_tapped_tokens,
    create_tokens_arriving, each_opponent, permanents, target, you,
};
use vellum_card::prelude::{
    Duration, Keywords, Objects, Players, Trigger, TriggerEvent, add_counters, controller_of,
    create_tokens, destroy, exile, for_each_object, modify, sequence, this, those,
};
use vellum_card::{
    Amount, Arrival, CardDef, Effect, Face, LayerSpec, Modification, Subject, Types, card,
};

use crate::facade::card::{Ability, SpecIx, TargetKind, TargetSpec};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Event;
use crate::facade::state::{AttackTarget, CounterKind, Target, TurnStep, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, GameTable, Opt, Profile, Scratch, State};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast};
use super::effects::resolve;
use super::events::{CARDS, DECK, INSECT, put};

/// An ability that does `effect`.
const fn does(effect: &'static Effect) -> Ability {
    Ability::activated(vellum_card::Cost::NONE).effect(effect)
}

static TAPPED_INSECT: Ability = does(&create_tapped_tokens(you(), &INSECT, 1));
static THEIR_TAPPED_INSECT: Ability = does(&create_tapped_tokens(each_opponent(), &INSECT, 1));
static ATTACKING_INSECT: Ability =
    does(&create_attacking_tokens(you(), &INSECT, 1, each_opponent()));
static THEIR_ATTACKING_INSECT: Ability = does(&create_attacking_tokens(
    each_opponent(),
    &INSECT,
    1,
    each_opponent(),
));
static COUNTED_INSECT: Ability = does(&create_tokens_arriving(
    you(),
    &INSECT,
    Amount::Fixed(1),
    Arrival {
        counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
        ..Arrival::NONE
    },
));
const ANY_PERMANENT: TargetSpec = TargetSpec::one(TargetKind::Permanent, Filter::Any);
static ATTACKING_COPY: Ability = does(&create_copies_arriving(
    you(),
    target(),
    Amount::Fixed(1),
    None,
    &Arrival::attacking(each_opponent()),
))
.targeting(&[ANY_PERMANENT]);

/// "For each attacking creature, its controller's opponent creates a token that's a copy of it
/// and that's blocking it."
static BLOCKING_COPIES: Ability = does(&create_copies_blocking(
    each_opponent(),
    permanents(Filter::Attacking),
));

/// A game whose turn 1 is `active`'s, at `step`, with a land of `active`'s on the battlefield
/// to be the source of abilities.
fn game_at(step: TurnStep) -> (GameTable, State, Scratch, Seat, Slot) {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    let active = Seat::P0;
    s.board().begin_at(1, active, step);
    let mut x = Scratch::recording();
    let land = put(&t, &mut s, &mut x, active, "Test Land");
    x.events.drain();
    (t, s, x, active, land)
}

/// The one Insect token on the battlefield.
fn insect(s: &State, t: &GameTable) -> Slot {
    let mut insects = s
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| s.definition_name(t, slot) == "Test Insect");
    let insect = insects.next().expect("an Insect");
    assert!(insects.next().is_none(), "one Insect");
    insect
}

/// [CR 603.2e](https://yawgatog.com/resources/magic-rules/#R6032e): "An ability that triggers
/// when a permanent “becomes tapped” or “becomes untapped” doesn't trigger if the permanent
/// enters the battlefield in that state." A token created tapped is tapped, and nothing taps it.
#[test]
fn a_token_created_tapped_never_becomes_tapped() {
    let (t, mut s, mut x, _, land) = game_at(TurnStep::PrecombatMain);
    let source = s.object_ref(land);
    assert!(resolve(&t, &mut s, &mut x, source, &TAPPED_INSECT, &[], &[]).is_none());
    let token = insect(&s, &t);
    assert!(s.object(token).is_tapped());
    assert!(!x.events.drain().any(|e| matches!(e, Event::Tap { .. })));
}

/// [CR 111.2](https://yawgatog.com/resources/magic-rules/#R1112): "The player who creates a
/// token is its owner. The token enters the battlefield under that player's control." A tapped
/// token an opponent creates is theirs, and tapped.
#[test]
fn a_token_an_opponent_creates_is_theirs_and_arrives_tapped() {
    let (t, mut s, mut x, active, land) = game_at(TurnStep::PrecombatMain);
    let source = s.object_ref(land);
    assert!(resolve(&t, &mut s, &mut x, source, &THEIR_TAPPED_INSECT, &[], &[]).is_none());
    let token = insect(&s, &t);
    let opponent = Seat::P1;
    assert_ne!(active, opponent);
    assert_eq!(s.object(token).owner(), Some(opponent));
    assert_eq!(s.controller(token), opponent);
    assert!(s.object(token).is_tapped());
}

/// [CR 508.4](https://yawgatog.com/resources/magic-rules/#R5084): "If a creature is put onto
/// the battlefield attacking, its controller chooses which defending player ... it's attacking
/// as it enters the battlefield". Created in the declare attackers step, it is attacking.
#[test]
fn a_token_created_attacking_in_combat_is_attacking() {
    let (t, mut s, mut x, _, land) = game_at(TurnStep::DeclareAttackers);
    let source = s.object_ref(land);
    assert!(resolve(&t, &mut s, &mut x, source, &ATTACKING_INSECT, &[], &[]).is_none());
    let token = insect(&s, &t);
    assert!(s.object(token).is_tapped());
    assert!(s.object(token).is_attacking());
}

/// Outside combat there is no attacking player (see CR 506.2), so a token created "tapped and
/// attacking" in a main phase is only tapped.
#[test]
fn a_token_created_attacking_outside_combat_is_only_tapped() {
    let (t, mut s, mut x, _, land) = game_at(TurnStep::PrecombatMain);
    let source = s.object_ref(land);
    assert!(resolve(&t, &mut s, &mut x, source, &ATTACKING_INSECT, &[], &[]).is_none());
    let token = insect(&s, &t);
    assert!(s.object(token).is_tapped());
    assert!(!s.object(token).is_attacking());
}

/// [CR 506.3b](https://yawgatog.com/resources/magic-rules/#R5063b): "If an effect would put a
/// creature onto the battlefield attacking under the control of any player except an
/// attacking player, that creature does enter the battlefield, but it's never considered to
/// be an attacking creature."
#[test]
fn a_token_created_attacking_for_a_player_not_attacking_is_not_attacking() {
    let (t, mut s, mut x, _, land) = game_at(TurnStep::DeclareAttackers);
    let source = s.object_ref(land);
    assert!(
        resolve(
            &t,
            &mut s,
            &mut x,
            source,
            &THEIR_ATTACKING_INSECT,
            &[],
            &[]
        )
        .is_none()
    );
    let token = insect(&s, &t);
    assert_eq!(s.controller(token), Seat::P1);
    assert!(s.object(token).is_tapped());
    assert!(!s.object(token).is_attacking());
}

/// [CR 506.3a](https://yawgatog.com/resources/magic-rules/#R5063a): "If an effect would put a
/// noncreature permanent onto the battlefield attacking or blocking, the permanent does enter
/// the battlefield but it's never considered to be an attacking or blocking permanent." A copy
/// of a land created "tapped and attacking" is a tapped land out of combat.
#[test]
fn a_copy_of_a_noncreature_permanent_created_attacking_is_not_attacking() {
    let (t, mut s, mut x, active, land) = game_at(TurnStep::DeclareAttackers);
    let source = s.object_ref(land);
    // A creature would have to choose between the player and the planeswalker.
    put(&t, &mut s, &mut x, Seat::P1, "Test Walker");
    let targets = [Target::object(SpecIx::new(0), source)];
    assert!(resolve(&t, &mut s, &mut x, source, &ATTACKING_COPY, &targets, &[]).is_none());
    let copies: Vec<Slot> = s
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| slot != land && s.definition_name(&t, slot) == "Test Land")
        .collect();
    let [copy] = copies.as_slice() else {
        panic!("one copy, not {copies:?}");
    };
    assert_eq!(s.object(*copy).zone(), Zone::Battlefield);
    assert_eq!(s.controller(*copy), active);
    assert!(s.object(*copy).is_tapped());
    assert!(!s.object(*copy).is_attacking());
}

/// An enchantment that asks which creatures are attacking: "Attacking creatures have trample."
static BANNER: CardDef = card(
    "Test Banner",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Attacking),
            condition: None,
            modifications: &[Modification::AddKeywords(vellum_card::Keywords::TRAMPLE)],
        })])],
);
static WALKER: CardDef = card(
    "Test Bannered Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static INSECT_MAKER: CardDef = CardDef {
    tokens: &[&INSECT],
    ..card(
        "Test Insect Maker",
        &[Face::EMPTY.types(Types::ENCHANTMENT)],
    )
};
static BANNER_CARDS: CardTable = CardTable::new(&[&LAND, &BANNER, &WALKER, &INSECT_MAKER]);
static TWO_ATTACKING_INSECTS: Ability =
    does(&create_attacking_tokens(you(), &INSECT, 2, each_opponent()));

/// Each of two tokens created attacking may attack the planeswalker (see CR 508.4). A static
/// ability that asks which creatures are attacking is applied again after the first token's
/// choice, before the second token's is carried out.
#[test]
fn two_tokens_created_attacking_beside_a_static_ability_may_attack_one_planeswalker() {
    let mine = &[
        (1, "Test Banner"),
        (1, "Test Insect Maker"),
        (5, "Test Land"),
    ];
    let theirs = &[(1, "Test Bannered Walker"), (6, "Test Land")];
    let t = GameTable::new(Format::CONSTRUCTED, &BANNER_CARDS, [mine, theirs]).unwrap();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::DeclareAttackers);
    let mut x = Scratch::new();
    let maker = put(&t, &mut s, &mut x, Seat::P0, "Test Insect Maker");
    put(&t, &mut s, &mut x, Seat::P0, "Test Banner");
    let walker = put(&t, &mut s, &mut x, Seat::P1, "Test Bannered Walker");
    let source = s.object_ref(maker);
    // Each token's answers are the player, then the planeswalker.
    let question = resolve(
        &t,
        &mut s,
        &mut x,
        source,
        &TWO_ATTACKING_INSECTS,
        &[],
        &[1, 1],
    );
    assert!(question.is_none());
    let insects: Vec<Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.definition_name(&t, slot) == "Test Insect")
        .collect();
    assert_eq!(insects.len(), 2);
    for insect in insects {
        assert_eq!(
            s.object(insect).attack_target(),
            Some(AttackTarget::Planeswalker(walker))
        );
    }
}

/// [CR 122.6](https://yawgatog.com/resources/magic-rules/#R1226): an object "given counters as
/// it enters the battlefield" has them as it arrives.
#[test]
fn a_token_created_with_counters_has_them() {
    let (t, mut s, mut x, _, land) = game_at(TurnStep::PrecombatMain);
    let source = s.object_ref(land);
    assert!(resolve(&t, &mut s, &mut x, source, &COUNTED_INSECT, &[], &[]).is_none());
    let token = insect(&s, &t);
    assert_eq!(s.counters_of(token, CounterKind::PlusOne), 2);
    assert!(!s.object(token).is_tapped());
}

/// Which defender each token arriving attacking attacks is asked as it resolves (see
/// CR 508.4), so an ability that creates them says it may pause; tokens arriving only tapped
/// ask nothing.
#[test]
fn an_arrival_attacking_named_players_may_ask() {
    assert!(ATTACKING_INSECT.asks());
    assert!(ATTACKING_COPY.asks());
    assert!(!TAPPED_INSECT.asks());
}

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);
static SPHINX: CardDef = card(
    "Test Sphinx",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(4, 4)],
);

const fn free_instant(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

/// "Create a 1/1 Insect."
static HATCH: CardDef = card(
    "Test Hatch",
    &[free_instant(&[Ability::spell().effect(&create_tokens(
        you(),
        &INSECT,
        1,
    ))])],
)
.creating(&[&INSECT]);

/// "Gain control of target creature."
static STEAL: CardDef = card(
    "Test Steal",
    &[free_instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])],
);

/// "Exile target creature."
static BANISH: CardDef = card(
    "Test Banish",
    &[free_instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&exile(target()))])],
);

/// "Exile any number of target creatures. For each creature exiled this way, its controller
/// creates a 4/4 Sphinx."
static NEED: CardDef = card(
    "Test Need",
    &[free_instant(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            exile(target()),
            for_each_object(
                those(),
                &create_tokens(controller_of(Objects::Each), &SPHINX, 1),
            ),
        ]))])],
)
.creating(&[&SPHINX]);

static STATUE: CardDef = card(
    "Test Statue",
    &[Face {
        keywords: Keywords::INDESTRUCTIBLE,
        ..Face::EMPTY.types(Types::CREATURE).power_toughness(0, 4)
    }],
);

/// "Destroy up to three target creatures. For each of those creatures, its controller creates a
/// 4/4 Sphinx."
static RAZE: CardDef = card(
    "Test Raze",
    &[free_instant(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            destroy(target()),
            for_each_object(
                target(),
                &create_tokens(controller_of(Objects::Each), &SPHINX, 1),
            ),
        ]))])],
)
.creating(&[&SPHINX]);

/// "Whenever one or more creatures enter under your control, put a slime counter on this
/// enchantment."
static WITNESS: CardDef = card(
    "Test Witness",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Enters,
                    Subject::A(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                )
                .batched()
            },
        )
        .effect(&add_counters(this(), CounterKind::Slime, 1))],
        ..Face::EMPTY
    }],
);

static EXILE_CARDS: CardTable = CardTable::new(&[
    &LAND, &BEAR, &STATUE, &HATCH, &STEAL, &BANISH, &NEED, &RAZE, &WITNESS,
]);
const EXILE_DECK: &Decklist = &[
    (26, "Test Land"),
    (1, "Test Statue"),
    (1, "Test Raze"),
    (4, "Test Bear"),
    (2, "Test Hatch"),
    (2, "Test Steal"),
    (2, "Test Banish"),
    (1, "Test Need"),
    (1, "Test Witness"),
];

/// `player`, who has priority, casts their free card `name` at `targets`. Neither the number of
/// targets nor the targets are asked for where only one answer is possible.
fn casts(g: &mut Game, player: Seat, name: &str, targets: &[Slot]) {
    let card = g.give(player, name, Zone::Hand);
    g.pick(cast(card));
    if g.current().kind == DecisionKind::TargetCount {
        g.pick(Opt::Number(targets.len() as _));
    }
    for &target in targets {
        if g.current().kind == DecisionKind::Target {
            g.pick_object(target);
        }
    }
}

/// Casts [`NEED`] at `targets`.
fn casts_need(g: &mut Game, targets: &[Slot]) {
    casts(g, g.me, NEED.name, targets);
}

fn settle(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    g.decide();
    g.main(g.me);
}

/// How many permanents named `name` each player controls: the player whose turn it is, then the
/// other.
fn each_has(g: &mut Game, name: &str) -> [usize; 2] {
    g.current();
    [g.me, g.them].map(|player| {
        (g.s.battlefield().iter())
            .filter(|&&slot| g.s.definition_name(&g.t, slot) == name)
            .filter(|&&slot| g.s.derived(slot).controller == player)
            .count()
    })
}

/// Each player creates a Sphinx for each creature they controlled that was exiled, and all of the
/// Sphinxes enter in one event, so "whenever one or more creatures enter under your control"
/// triggers once for a player who gets two (see CR 608.2f and CR 603.2c).
#[test]
fn tokens_for_each_exiled_creature_enter_in_one_event() {
    let mut g = Game::with(&EXILE_CARDS, EXILE_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let mine = [(); 2].map(|()| g.give(me, "Test Bear", Zone::Battlefield));
    let theirs = g.give(them, "Test Bear", Zone::Battlefield);
    let spared = g.give(them, "Test Bear", Zone::Battlefield);
    let witnesses = [me, them].map(|player| g.give(player, "Test Witness", Zone::Battlefield));
    casts_need(&mut g, &[mine[0], theirs, mine[1]]);
    settle(&mut g);
    assert_eq!(each_has(&mut g, "Test Sphinx"), [2, 1]);
    assert_eq!(each_has(&mut g, "Test Bear"), [0, 1]);
    assert_eq!(g.s.object(spared).zone(), Zone::Battlefield);
    let slime = witnesses.map(|slot| g.s.counters_of(slot, CounterKind::Slime));
    assert_eq!(slime, [1, 1]);
}

/// An illegal target isn't exiled (see CR 608.2b), so nobody creates a token for it.
#[test]
fn a_target_that_left_in_response_gives_no_token() {
    let mut g = Game::with(&EXILE_CARDS, EXILE_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, "Test Bear", Zone::Battlefield);
    let theirs = g.give(them, "Test Bear", Zone::Battlefield);
    casts_need(&mut g, &[mine, theirs]);
    casts(&mut g, me, BANISH.name, &[mine]);
    settle(&mut g);
    assert_eq!(each_has(&mut g, "Test Sphinx"), [0, 1]);
}

/// The player who controlled a stolen creature as it was exiled creates the token, though another
/// player owns it (see CR 608.2h). A stolen token counts too, though it soon ceases to exist.
#[test]
fn the_last_controller_of_a_stolen_creature_creates_the_token() {
    let mut g = Game::with(&EXILE_CARDS, EXILE_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let card = g.give(me, "Test Bear", Zone::Battlefield);
    casts(&mut g, me, HATCH.name, &[]);
    settle(&mut g);
    let token = insect(&g.s, &g.t);
    g.main(them);
    for stolen in [card, token] {
        casts(&mut g, them, STEAL.name, &[stolen]);
        while !g.s.stack().is_empty() {
            g.pass_both();
        }
        g.main(them);
    }
    assert_eq!(each_has(&mut g, "Test Insect"), [0, 1]);
    g.main(me);
    casts_need(&mut g, &[card, token]);
    settle(&mut g);
    assert_eq!(each_has(&mut g, "Test Insect"), [0, 0]);
    assert_eq!(each_has(&mut g, "Test Sphinx"), [0, 2]);
}

/// "For each of those creatures" includes one that an instruction could not destroy, beside one
/// that it did.
#[test]
fn each_of_those_creatures_gives_a_token_destroyed_or_not() {
    let mut g = Game::with(&EXILE_CARDS, EXILE_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let statue = g.give(them, "Test Statue", Zone::Battlefield);
    casts(&mut g, me, RAZE.name, &[bear, statue]);
    settle(&mut g);
    assert_eq!(each_has(&mut g, "Test Statue"), [0, 1]);
    assert_eq!(each_has(&mut g, "Test Bear"), [0, 0]);
    assert_eq!(each_has(&mut g, "Test Sphinx"), [1, 1]);
}

/// The spell may have no target, and then it creates nothing.
#[test]
fn no_exiled_creature_gives_no_token() {
    let mut g = Game::with(&EXILE_CARDS, EXILE_DECK, Profile::EXACT);
    g.give(g.me, "Test Bear", Zone::Battlefield);
    casts_need(&mut g, &[]);
    settle(&mut g);
    assert_eq!(each_has(&mut g, "Test Sphinx"), [0, 0]);
    assert_eq!(each_has(&mut g, "Test Bear"), [1, 0]);
}

/// [CR 509.4](https://yawgatog.com/resources/magic-rules/#R5094): a creature put onto the
/// battlefield blocking is "blocking" the creature the effect names. Each copy blocks the one it
/// copies and no other, and the copied creature becomes blocked.
#[test]
fn each_copy_created_blocking_blocks_the_creature_it_copies() {
    let (t, mut s, mut x, _, land) = game_at(TurnStep::DeclareAttackers);
    let source = s.object_ref(land);
    for _ in 0..2 {
        assert!(resolve(&t, &mut s, &mut x, source, &ATTACKING_INSECT, &[], &[]).is_none());
    }
    let attackers: Vec<Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).is_attacking())
        .collect();
    assert_eq!(attackers.len(), 2);
    assert!(resolve(&t, &mut s, &mut x, source, &BLOCKING_COPIES, &[], &[]).is_none());
    let mut blocked = Vec::new();
    for slot in s.battlefield().iter().copied() {
        if s.object(slot).is_blocking() {
            assert_eq!(s.controller(slot), Seat::P1);
            let theirs: Vec<Slot> = s.object(slot).blocked_attackers().iter().collect();
            assert_eq!(theirs.len(), 1);
            blocked.extend(theirs);
        }
    }
    blocked.sort_unstable();
    assert_eq!(blocked, attackers);
    assert!(attackers.iter().all(|&slot| s.object(slot).is_blocked()));
}
