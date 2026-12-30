//! Delayed triggered abilities that carry an object ([CR 603.7c]): "A delayed triggered
//! ability that refers to a particular object still affects it even if the object changes
//! characteristics. However, if that object is no longer in the zone it's expected to be in at
//! the time the delayed triggered ability resolves, the ability won't affect it." A test-only
//! Flickerwisp exiles a permanent as it enters and returns that card to the battlefield under
//! its owner's control at the beginning of the next end step.
//!
//! [CR 603.7c]: https://yawgatog.com/resources/magic-rules/#R6037c

use vellum_card::effect::build::{
    add_counters, cards_in, carried_object, carried_objects_you_control, choose, create_copy,
    create_copy_except, delay_with, draw, exile, grant_trigger, modify, permit_cast,
    return_to_battlefield, return_to_hand, sacrifice, sequence, target, target_player, those, you,
};

use vellum_card::definition::Shape;
use vellum_card::{
    Amount, CastTerms, CopyChange, CopyException, Cost, CounterKind, Duration, Effect, ExceptIx,
    Keywords, Modification, Objects, Prompt, Purpose, Replacement, Rewrite,
};

use super::LAND;
use super::cast::{BEAR, Game, object_index};
use super::effects::resolve;
use super::events::with_game;
use crate::facade::card::{
    Ability, CardDef, Face, FaceIx, Players, SpecIx, TargetSpec, Trigger, Types,
};
use crate::facade::decision::Opt;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::resolution::Resolution;
use crate::facade::state::{Target, TurnStep, Zone, ZoneKey};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Profile, zones};

/// "When this creature enters, exile another target permanent. Return that card to the
/// battlefield under its owner's control at the beginning of the next end step."
static FLICKERWISP: CardDef = CardDef {
    name: "Test Flickerwisp",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(1),
        abilities: &[
            Ability::triggered(&Trigger::ENTERS)
                .targeting(&[TargetSpec::permanent(Filter::Any).other()])
                .effect(&sequence(&[exile(target()), delay_with(1, those())])),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&return_to_battlefield(carried_object())),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &FLICKERWISP]);
const DECK: &Decklist = &[(30, "Test Land"), (5, "Test Bear"), (5, "Test Flickerwisp")];

/// Puts a Test Flickerwisp of the starting player's onto the battlefield and resolves its
/// enters ability, targeting `permanent`.
fn flicker(g: &mut Game, permanent: Slot) {
    let wisp = g.give(g.me, "Test Flickerwisp", Zone::Library);
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        wisp,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    // A target that is the only one legal is chosen without asking.
    if g.decide().kind == DecisionKind::Target {
        g.pick_object(permanent);
    }
    while !g.s.stack().is_empty() || !g.s.triggers().is_empty() {
        g.choose(Choice(0));
    }
    // State-based actions are checked before the next decision.
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    assert_eq!(g.s.delayed().len(), 1, "the return waits for the end step");
}

/// Changes the game as an ability of `source` does, then brings the layers up to date.
fn with_game_at(
    g: &mut Game,
    source: Slot,
    body: impl FnOnce(&mut crate::facade::game::Game, &mut Resolution),
) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    with_game(&g.t, &mut g.s, &mut g.x, source, body);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
}

/// A game in the starting player's precombat main phase. Each player has a land in hand,
/// so every main phase of theirs is a decision and the game stops there.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for player in [g.me, g.them] {
        g.give(player, "Test Land", Zone::Hand);
    }
    g
}

/// Passes, declares no attackers and plays no land until the turn after this one begins,
/// through this turn's end step.
fn to_next_turn(g: &mut Game) {
    let me = g.s.turn().active();
    while g.s.turn().active() == me {
        g.decide();
        g.choose(Choice(0));
    }
}

#[test]
fn a_card_that_left_exile_before_the_end_step_stays_where_it_went() {
    let mut g = game();
    let bear = g.give(g.them, "Test Bear", Zone::Battlefield);
    flicker(&mut g, bear);
    let exiled = g.s.object_ref(bear);
    let wisp =
        *g.s.battlefield()
            .iter()
            .find(|&&slot| g.s.definition_name(&g.t, slot) == "Test Flickerwisp")
            .unwrap();
    with_game_at(&mut g, wisp, |game, _| {
        zones::move_to(game, exiled, Zone::Graveyard, Reason::Effect).unwrap();
    });
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    to_next_turn(&mut g);
    assert!(g.s.delayed().is_empty());
    // CR 603.7c: it is no longer in the zone it was expected to be in.
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
}

static COPIER: CardDef = CardDef {
    name: "Test Transforming Copier",
    shape: Shape::Transforming,
    tokens: &[],
    faces: &[
        Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .for_shape(Shape::Transforming, FaceIx::FRONT)
            .types(Types::CREATURE)
            .power_toughness(2, 2),
        Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .for_shape(Shape::Transforming, FaceIx::BACK)
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .excepts(&[CopyException(&[CopyChange::AddKeywords(Keywords::HASTE)])])
            .abilities(&[
                Ability::activated(Cost::TAP)
                    .target(&TargetSpec::creature().other())
                    .effect(&sequence(&[
                        create_copy_except(you(), target(), ExceptIx::new(0)),
                        delay_with(1, those()),
                    ])),
                Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                    .effect(&sacrifice(carried_objects_you_control())),
            ]),
    ],
};

static DOUBLER: CardDef = CardDef {
    name: "Test Token Doubler",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::tokens_created(
            Players::You,
            Rewrite::Multiply(2),
        ))])],
};

fn copy_with_haste(doubled: bool) -> (Game, Slot, Vec<Slot>) {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &COPIER, &DOUBLER]);
    let mut g = Game::with(
        &CARDS,
        &[
            (30, "Test Land"),
            (5, "Test Bear"),
            (1, COPIER.name),
            (1, DOUBLER.name),
        ],
        Profile::EXACT,
    );
    for player in [g.me, g.them] {
        g.give(player, "Test Land", Zone::Hand);
    }
    let source = g.give(g.me, COPIER.name, Zone::Battlefield);
    let permanent = g.s.permanent_at(source).unwrap();
    g.s.transform_permanent(&g.t, permanent, FaceIx::BACK);
    let original = g.give(g.me, BEAR.name, Zone::Battlefield);
    if doubled {
        g.give(g.me, DOUBLER.name, Zone::Battlefield);
    }
    g.pick(Opt::Activate {
        slot: source,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(0)),
    });
    if g.decide().kind == DecisionKind::Target {
        g.pick_object(original);
    }
    g.pass_both();
    let tokens =
        g.s.battlefield()
            .iter()
            .copied()
            .filter(|&slot| g.s.object(slot).is_token())
            .collect();
    (g, original, tokens)
}

#[test]
fn a_copy_of_a_token_keeps_the_back_face_copy_exception_after_ability_loss() {
    static LOSE: Ability = Ability::activated(Cost::NONE)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::LoseAllAbilities],
            Duration::Indefinite,
        ));
    static COPY: Ability = Ability::activated(Cost::NONE)
        .target(&TargetSpec::creature())
        .effect(&create_copy(you(), target()));
    let (mut g, original, tokens) = copy_with_haste(false);
    let &[token] = tokens.as_slice() else {
        panic!("one copy")
    };
    assert!(!g.s.keywords(&g.t, original).contains(Keywords::HASTE));
    assert!(g.s.keywords(&g.t, token).contains(Keywords::HASTE));
    let source = g.s.object_ref(original);
    let targets = [Target::object(SpecIx::new(0), g.s.object_ref(token))];
    assert!(resolve(&g.t, &mut g.s, &mut g.x, source, &LOSE, &targets, &[]).is_none());
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert!(!g.s.keywords(&g.t, token).contains(Keywords::HASTE));

    assert!(resolve(&g.t, &mut g.s, &mut g.x, source, &COPY, &targets, &[]).is_none());
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let later =
        *g.s.battlefield()
            .iter()
            .find(|&&slot| slot != token && g.s.object(slot).is_token())
            .unwrap();
    assert!(g.s.keywords(&g.t, later).contains(Keywords::HASTE));

    to_next_turn(&mut g);
    assert!(g.s.permanent_at(token).is_none());
    assert!(g.s.permanent_at(later).is_some());
}

#[test]
fn one_delayed_trigger_sacrifices_both_tokens_created_by_replacement() {
    let (mut g, original, tokens) = copy_with_haste(true);
    assert_eq!(tokens.len(), 2);
    assert_eq!(g.s.delayed().len(), 1);
    assert!(
        tokens
            .iter()
            .all(|&slot| g.s.keywords(&g.t, slot).contains(Keywords::HASTE))
    );
    to_next_turn(&mut g);
    assert!(g.s.delayed().is_empty());
    assert!(tokens.iter().all(|&slot| g.s.permanent_at(slot).is_none()));
    assert!(g.s.permanent_at(original).is_some());
}

/// Apple of Eden's shape: "{0}: Exile all cards from target opponent's hand. You may play those
/// cards this turn. Until end of turn, whenever you play a land or cast a spell this way, its owner
/// draws a card. At the beginning of the next end step, return the exiled cards to their owner's
/// hand."
static RELIC: CardDef = CardDef {
    name: "Test Relic",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::opponent())
                .effect(&sequence(&[
                    exile(cards_in(Zone::Hand, &target_player(), Filter::Any)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfTurn,
                        CastTerms::PLAIN.played(),
                    ),
                    delay_with(1, those()),
                    delay_with(2, those()),
                ])),
            Ability::triggered(&Trigger::PLAYS_THIS_WAY)
                .effect(&draw(Players::OwnerOf(Objects::TriggeredOn), 1)),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&return_to_hand(carried_object())),
        ])],
};

/// A game in which the relic has exiled `hand` lands from the opponent's hand, and those cards.
fn relic(hand: usize) -> (Game, Vec<Slot>) {
    static CARDS: CardTable = CardTable::new(&[&LAND, &RELIC]);
    let mut g = Game::with(
        &CARDS,
        &[(39, "Test Land"), (1, RELIC.name)],
        Profile::EXACT,
    );
    for slot in
        g.s.zone(ZoneKey::Of(g.them, Zone::Hand))
            .sorted(|slot| slot)
    {
        g.s.move_object(
            &mut event::Sink::off(),
            slot,
            Zone::Library,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
    }
    let lands: Vec<Slot> = (0..hand)
        .map(|_| g.give(g.them, "Test Land", Zone::Hand))
        .collect();
    let source = g.give(g.me, RELIC.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: source,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(0)),
    });
    g.pass_both();
    assert!(
        lands
            .iter()
            .all(|&slot| g.s.object(slot).zone() == Zone::Exile)
    );
    (g, lands)
}

fn hand_size(g: &Game) -> u32 {
    g.s.zone(ZoneKey::Of(g.them, Zone::Hand)).count()
}

/// The land's owner draws, whether the ability carries one card or several, and even if the land
/// has left before the ability resolves: a card's owner is the same wherever it went.
#[test]
fn a_land_played_this_way_draws_its_owner_a_card() {
    for (hand, leaves) in [(1, false), (3, false), (3, true)] {
        let (mut g, lands) = relic(hand);
        g.pick(Opt::PlayLand(lands[0]));
        assert_eq!(g.s.stack().len(), 1, "{hand} cards exiled");
        assert_eq!(hand_size(&g), 0);
        if leaves {
            event::move_one(
                &mut g.s,
                &g.t,
                &mut g.x.events,
                lands[0],
                Zone::Graveyard,
                Reason::Effect,
            )
            .unwrap();
        }
        g.pass_both();
        assert_eq!(hand_size(&g), 1);
        assert_eq!(g.s.delayed().len(), 2);
        to_next_turn(&mut g);
        assert!(g.s.delayed().is_empty());
        // The other cards were still in exile, so they returned.
        let returned = |&slot: &Slot| g.s.object(slot).zone() == Zone::Hand;
        assert!(lands[1..].iter().all(returned));
    }
}

/// A land that the effect did not exile triggers nothing.
#[test]
fn a_land_played_from_hand_is_not_played_this_way() {
    let (mut g, _) = relic(2);
    let own = g.give(g.me, "Test Land", Zone::Hand);
    g.pick(Opt::PlayLand(own));
    assert!(g.s.stack().is_empty());
    assert_eq!(hand_size(&g), 0);
}

static TWINFLAME_TEST: CardDef = CardDef {
    name: "Test Twinflame",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .excepts(&[CopyException(&[CopyChange::AddKeywords(Keywords::HASTE)])])
        .abilities(&[
            Ability::spell()
                .target(&TargetSpec::up_to(
                    u8::MAX,
                    vellum_card::TargetKind::Permanent,
                    vellum_card::phrases::creature_you_control(),
                ))
                .effect(&vellum_card::effect::build::sequence(&[
                    vellum_card::effect::build::for_each_object(
                        target(),
                        &create_copy_except(you(), Objects::Each, ExceptIx::new(0)),
                    ),
                    delay_with(1, those()),
                ])),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&exile(Objects::Carried)),
        ])],
};

static TRANSFORM_SOURCE: CardDef = CardDef {
    name: "Test Transform Source",
    shape: Shape::Transforming,
    tokens: &[],
    faces: &[
        Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .for_shape(Shape::Transforming, FaceIx::FRONT)
            .types(Types::CREATURE)
            .power_toughness(1, 1),
        Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .for_shape(Shape::Transforming, FaceIx::BACK)
            .types(Types::CREATURE)
            .power_toughness(4, 4),
    ],
};

fn cast_twinflame(g: &mut Game, card: Slot, targets: &[Slot]) {
    g.pick(Opt::Cast {
        slot: card,
        face: FaceIx::FRONT,
        costs: vellum_card::Castings::NONE,
    });
    assert_eq!(g.current().kind, DecisionKind::TargetCount);
    g.pick(Opt::Number(targets.len() as u8));
    let mut left = targets.to_vec();
    while g.current().kind == DecisionKind::Target {
        let d = g.current();
        let next = left.remove(0);
        g.choose(super::cast::object_index(&d, next).expect("target offered"));
    }
}

#[test]
fn twinflame_zero_targets_creates_no_tokens_or_delayed_trigger() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &TWINFLAME_TEST]);
    let mut g = Game::with(
        &CARDS,
        &[(30, "Test Land"), (2, BEAR.name), (2, TWINFLAME_TEST.name)],
        Profile::EXACT,
    );
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let spell = g.give(g.me, TWINFLAME_TEST.name, Zone::Hand);
    cast_twinflame(&mut g, spell, &[]);
    g.pass_both();
    assert!(g.s.delayed().is_empty());
    assert!(
        g.s.battlefield()
            .iter()
            .all(|&slot| !g.s.object(slot).is_token())
    );
}

#[test]
fn twinflame_copies_surviving_transformed_and_doubled_and_spares_unrelated_copy() {
    static COPY: Ability = Ability::activated(Cost::NONE)
        .target(&TargetSpec::creature())
        .effect(&create_copy(you(), target()));
    static CARDS: CardTable =
        CardTable::new(&[&LAND, &BEAR, &TWINFLAME_TEST, &TRANSFORM_SOURCE, &DOUBLER]);
    let mut g = Game::with(
        &CARDS,
        &[
            (30, "Test Land"),
            (2, BEAR.name),
            (2, TWINFLAME_TEST.name),
            (2, TRANSFORM_SOURCE.name),
            (1, DOUBLER.name),
        ],
        Profile::EXACT,
    );
    for player in [g.me, g.them] {
        g.give(player, "Test Land", Zone::Hand);
    }
    let transformed = g.give(g.me, TRANSFORM_SOURCE.name, Zone::Battlefield);
    let perm = g.s.permanent_at(transformed).unwrap();
    g.s.transform_permanent(&g.t, perm, FaceIx::BACK);
    let doomed = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.me, DOUBLER.name, Zone::Battlefield);
    let spell = g.give(g.me, TWINFLAME_TEST.name, Zone::Hand);

    cast_twinflame(&mut g, spell, &[transformed, doomed]);
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        doomed,
        Zone::Graveyard,
        Reason::Effect,
    )
    .unwrap();
    g.pass_both();

    let tokens: Vec<Slot> =
        g.s.battlefield()
            .iter()
            .copied()
            .filter(|&slot| g.s.object(slot).is_token())
            .collect();
    assert_eq!(tokens.len(), 2, "one target doubled into two tokens");
    assert_eq!(g.s.delayed().len(), 1);
    for &tok in &tokens {
        assert_eq!(g.s.power(&g.t, tok), 4);
        assert!(g.s.keywords(&g.t, tok).contains(Keywords::HASTE));
    }

    // An unrelated copy of one hasty token keeps haste and is NOT exiled at end step.
    let source = g.s.object_ref(transformed);
    let targets = [Target::object(SpecIx::new(0), g.s.object_ref(tokens[0]))];
    assert!(resolve(&g.t, &mut g.s, &mut g.x, source, &COPY, &targets, &[]).is_none());
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let unrelated: Vec<Slot> =
        g.s.battlefield()
            .iter()
            .copied()
            .filter(|&slot| g.s.object(slot).is_token() && !tokens.contains(&slot))
            .collect();
    assert_eq!(unrelated.len(), 2, "doubler doubled the unrelated copy too");
    assert!(
        unrelated
            .iter()
            .all(|&slot| g.s.keywords(&g.t, slot).contains(Keywords::HASTE))
    );

    to_next_turn(&mut g);
    assert!(g.s.delayed().is_empty());
    assert!(tokens.iter().all(|&slot| g.s.permanent_at(slot).is_none()));
    assert!(
        unrelated
            .iter()
            .all(|&slot| g.s.permanent_at(slot).is_some())
    );
}

#[test]
fn twinflame_cast_in_end_step_lasts_until_next_turns_end_step() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &TWINFLAME_TEST]);
    let mut g = Game::with(
        &CARDS,
        &[(30, "Test Land"), (2, BEAR.name), (2, TWINFLAME_TEST.name)],
        Profile::EXACT,
    );
    for player in [g.me, g.them] {
        g.give(player, "Test Land", Zone::Hand);
    }
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let spell = g.give(g.me, TWINFLAME_TEST.name, Zone::Hand);

    g.at(g.me, TurnStep::End);
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    assert_eq!(g.s.turn().active(), g.me);
    assert_eq!(g.s.turn().step(), TurnStep::End);
    cast_twinflame(&mut g, spell, &[bear]);
    g.pass_both();
    let token =
        *g.s.battlefield()
            .iter()
            .find(|&&slot| g.s.object(slot).is_token())
            .expect("token created during end step");
    assert_eq!(g.s.delayed().len(), 1);
    let created_turn = g.s.turn().number();

    // Passing out of this end step into the opponent's turn must NOT exile the token yet.
    to_next_turn(&mut g);
    assert_eq!(
        g.s.delayed().len(),
        1,
        "delayed trigger gone on turn {} (created on {}), active {:?}, step {:?}",
        g.s.turn().number(),
        created_turn,
        g.s.turn().active(),
        g.s.turn().step()
    );
    assert!(g.s.permanent_at(token).is_some());

    // The opponent's end step exiles it.
    to_next_turn(&mut g);
    assert!(g.s.delayed().is_empty());
    assert!(g.s.permanent_at(token).is_none());
}

/// "When this artifact is put into a graveyard from the battlefield, at the beginning of each of
/// your upkeeps for the rest of the game, remove all mire counters from a land that a mire counter
/// was put onto with this artifact but that a mire counter has not been removed from with this
/// artifact."
static TOMB: CardDef = CardDef {
    name: "Test Tomb",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::triggered(&Trigger::DIES).effect(&grant_trigger(1)),
            Ability::triggered(
                &Trigger::step(TurnStep::Upkeep, Players::You).until(Duration::Indefinite),
            )
            .effect(&sequence(&[
                choose(
                    you(),
                    Objects::Matching(
                        &Objects::NotedByThisStill(CounterKind::Mire),
                        Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::WithCounter(Some(CounterKind::Mire)),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                Effect::RemoveCounters {
                    objects: Objects::Those,
                    kind: Some(CounterKind::Mire),
                    count: Amount::AllCounters(&Objects::Those),
                    up_to: false,
                },
            ])),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Put a mire counter on target land", as an ability of the permanent it is resolved for.
static MARK: Ability = Ability::spell()
    .targeting(&[TargetSpec::permanent(Filter::Types(Types::LAND))])
    .effect(&add_counters(target(), CounterKind::Mire, 1));

static TOMB_CARDS: CardTable = CardTable::new(&[&LAND, &TOMB]);

/// A game with `tombs` Tombs and `lands` lands, all of the starting player's.
fn tomb_game(tombs: usize, lands: usize) -> (Game, Vec<Slot>, Vec<Slot>) {
    let mut g = Game::with(
        &TOMB_CARDS,
        &[(30, "Test Land"), (4, "Test Tomb")],
        Profile::EXACT,
    );
    let me = g.me;
    let tombs = (0..tombs)
        .map(|_| g.give(me, "Test Tomb", Zone::Battlefield))
        .collect();
    let lands = (0..lands)
        .map(|_| g.give(me, "Test Land", Zone::Battlefield))
        .collect();
    (g, tombs, lands)
}

/// Brings the layers up to date.
fn refresh(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
}

/// `source` puts a mire counter on `land`.
fn mark(g: &mut Game, source: Slot, land: Slot) {
    refresh(g);
    let source = g.s.object_ref(source);
    let targets = [Target::object(SpecIx::new(0), g.s.object_ref(land))];
    assert!(resolve(&g.t, &mut g.s, &mut g.x, source, &MARK, &targets, &[]).is_none());
}

fn mires(g: &Game, land: Slot) -> u64 {
    vellum_kernel::UnsignedNumber::to_u64(g.s.counters(land).get(CounterKind::Mire))
}

/// Puts `slot` into its owner's graveyard and resolves what that triggers.
fn to_graveyard(g: &mut Game, slot: Slot) {
    refresh(g);
    let sink = &mut g.x.events;
    event::move_one(&mut g.s, &g.t, sink, slot, Zone::Graveyard, Reason::Effect).unwrap();
    g.decide();
    while !g.s.stack().is_empty() || !g.s.triggers().is_empty() {
        g.choose(Choice(0));
        g.decide();
    }
}

/// Goes from the other player's end step through the next upkeep of the starting player, and
/// returns the lands of each choice asked for, which `pick` answers.
fn my_upkeep(g: &mut Game, pick: Slot) -> Vec<Vec<Slot>> {
    let mut asked = Vec::new();
    g.at(g.them, TurnStep::End);
    loop {
        let d = g.decide();
        if g.s.turn().active() == g.me && g.s.turn().step() > TurnStep::Upkeep {
            return asked;
        }
        if d.kind != DecisionKind::ChooseObject {
            g.choose(Choice(0));
            continue;
        }
        let offered = |slot: &Slot| object_index(&d, *slot).is_some();
        let mut lands: Vec<Slot> = g.s.battlefield().iter().copied().filter(offered).collect();
        lands.sort();
        asked.push(lands);
        g.pick_object(pick);
    }
}

#[test]
fn a_tomb_that_died_clears_one_land_each_upkeep_until_none_is_left() {
    let (mut g, tombs, lands) = tomb_game(1, 3);
    mark(&mut g, tombs[0], lands[0]);
    mark(&mut g, tombs[0], lands[1]);
    mark(&mut g, tombs[0], lands[1]);
    to_graveyard(&mut g, tombs[0]);
    assert_eq!(g.s.delayed().len(), 1);
    // The land that never had a counter is not offered.
    let asked = my_upkeep(&mut g, lands[1]);
    let mut both = vec![lands[0], lands[1]];
    both.sort();
    assert_eq!(asked, [both]);
    assert_eq!((mires(&g, lands[0]), mires(&g, lands[1])), (1, 0));
    // The only land left is not asked about.
    assert!(my_upkeep(&mut g, lands[0]).is_empty());
    assert_eq!(mires(&g, lands[0]), 0);
    // Nothing is left that it could ever name, so it no longer triggers.
    assert!(my_upkeep(&mut g, lands[0]).is_empty());
    assert!(g.s.delayed().is_empty());
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
}

#[test]
fn two_tombs_keep_separate_lands() {
    let (mut g, tombs, lands) = tomb_game(2, 2);
    mark(&mut g, tombs[0], lands[0]);
    mark(&mut g, tombs[1], lands[1]);
    to_graveyard(&mut g, tombs[0]);
    assert!(my_upkeep(&mut g, lands[0]).is_empty());
    assert_eq!((mires(&g, lands[0]), mires(&g, lands[1])), (0, 1));
}

#[test]
fn a_tomb_removes_the_counters_another_source_put_on_its_land_but_only_once() {
    let (mut g, tombs, lands) = tomb_game(2, 2);
    mark(&mut g, tombs[0], lands[0]);
    mark(&mut g, tombs[0], lands[1]);
    mark(&mut g, tombs[1], lands[0]);
    to_graveyard(&mut g, tombs[0]);
    my_upkeep(&mut g, lands[0]);
    assert_eq!((mires(&g, lands[0]), mires(&g, lands[1])), (0, 1));
    // The other artifact puts a new counter on it. The first one has already removed one from it.
    mark(&mut g, tombs[1], lands[0]);
    assert!(my_upkeep(&mut g, lands[1]).is_empty());
    assert_eq!((mires(&g, lands[0]), mires(&g, lands[1])), (1, 0));
}

#[test]
fn a_land_that_left_and_came_back_is_not_the_tombs_land() {
    let (mut g, tombs, lands) = tomb_game(1, 2);
    mark(&mut g, tombs[0], lands[0]);
    mark(&mut g, tombs[0], lands[1]);
    to_graveyard(&mut g, tombs[0]);
    for zone in [Zone::Graveyard, Zone::Battlefield] {
        refresh(&mut g);
        let sink = &mut g.x.events;
        event::move_one(&mut g.s, &g.t, sink, lands[0], zone, Reason::Effect).unwrap();
    }
    assert!(my_upkeep(&mut g, lands[1]).is_empty());
    assert_eq!(mires(&g, lands[1]), 0);
}

#[test]
fn a_land_without_a_mire_counter_cannot_be_chosen_but_is_still_the_tombs_land() {
    let (mut g, tombs, lands) = tomb_game(2, 2);
    mark(&mut g, tombs[0], lands[0]);
    mark(&mut g, tombs[0], lands[1]);
    let mut board = g.s.board();
    board.set_counters(lands[0], CounterKind::Mire, 0).unwrap();
    to_graveyard(&mut g, tombs[0]);
    assert!(my_upkeep(&mut g, lands[1]).is_empty());
    assert_eq!(mires(&g, lands[1]), 0);
    mark(&mut g, tombs[1], lands[0]);
    my_upkeep(&mut g, lands[0]);
    assert_eq!(mires(&g, lands[0]), 0);
}
