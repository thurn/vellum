//! 64-bit protocol quantities, token stack / trigger batch projection, O(1) appear acts,
//! human Declare "Attack with all", and single-pass batched trigger resolution.

use vellum_card::effect::build::{permanents, you};
use vellum_card::{
    Ability, Amount, CardDef, Colors, Comparison, Condition, Effect, Face, Filter, Keywords,
    ManaCost, Players, Subject as CardSubject, Trigger, TriggerEvent, Types, Zone,
};
use vellum_cards::CARDS;
use vellum_cards::names::{ISLAND, PLAINS};
use vellum_engine::{CardTable, GameTable, Seat, TurnStep};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_search::{Budget, GameAgent};
use vellum_session::prompt::{ButtonId, Click, ClickReply, ClickRequest};
use vellum_session::protocol::{
    Candidate, Combat, Counter, CounterView, GameEvent, Kind, Mana, ManaPool, ObjectId, ObjectView,
    Payment, PlayerState, PlayerView, PowerToughness, SessionId, Side, StackItem, Status,
    TargetRef, Why, ZoneName,
};
use vellum_session::script::{Act, Fact, Heard, Screen, Subject};
use vellum_session::{Game, Prepared, StopsSetting};

static SOLDIER_TOKEN: CardDef = CardDef {
    name: "Soldier",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: ManaCost::NONE,
        types: Types::CREATURE,
        colors: Colors::WHITE,
        power: Some(1),
        toughness: Some(1),
        keywords: Keywords::HASTE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static LEGION_MAKER: CardDef = CardDef {
    name: "Legion Maker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: ManaCost::NONE,
        types: Types::ARTIFACT,
        colors: Colors::NONE,
        abilities: &[
            Ability::triggered(&Trigger::ENTERS).effect(&Effect::CreateTokens {
                player: you(),
                token: &SOLDIER_TOKEN,
                count: Amount::Fixed(200),
                arrival: vellum_card::Arrival::NONE,
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[&SOLDIER_TOKEN],
};

static SOUL_WATCHER: CardDef = CardDef {
    name: "Soul Watcher",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: ManaCost::NONE,
        types: Types::ARTIFACT,
        colors: Colors::NONE,
        abilities: &[Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            CardSubject::A(Filter::Types(Types::CREATURE)),
        ))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Fixed(1),
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

const MILLION_SCENARIO: Scenario = Scenario::new("million_tokens")
    .at(1, P0, TurnStep::PrecombatMain)
    .permanents(P0, &[Permanent::new("Soul Watcher")])
    .hand(P0, &["Legion Maker"])
    .library(P0, &[ISLAND; 5])
    .permanents(P1, &[Permanent::new(PLAINS)])
    .library(P1, &[PLAINS; 5]);

const EXPECTED_TOKENS: u64 = 200;

/// "When Muster Watcher enters, if you control 250 or more creatures, you gain 1 life."
static MUSTER_WATCHER: CardDef = CardDef {
    name: "Muster Watcher",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: ManaCost::NONE,
        types: Types::ARTIFACT,
        colors: Colors::NONE,
        abilities: &[Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(250),
            ))
            .effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Fixed(1),
            })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

const MUSTER_SCENARIO: Scenario = Scenario::new("muster_of_tokens")
    .at(1, P0, TurnStep::PrecombatMain)
    .permanents(P0, &[Permanent::new("Muster Watcher")])
    .hand(P0, &["Legion Maker"])
    .library(P0, &[ISLAND; 5])
    .permanents(P1, &[Permanent::new(PLAINS)])
    .library(P1, &[PLAINS; 5]);

fn test_cards() -> &'static CardTable {
    let cards: Vec<&'static CardDef> = vec![
        &LEGION_MAKER,
        &SOUL_WATCHER,
        &MUSTER_WATCHER,
        CARDS.get(ISLAND).unwrap(),
        CARDS.get(PLAINS).unwrap(),
    ];
    Box::leak(Box::new(CardTable::new(cards.leak())))
}

fn prepare_game(cards: &'static CardTable, scenario: &Scenario) -> Game {
    let (table, state) = vellum_scenario::position(cards, scenario).unwrap();
    let random = vellum_search::agent("random").unwrap();
    let agent =
        |t: &GameTable| -> Box<dyn GameAgent + Send> { (random.new)(t, 1, Budget::DEFAULT) };
    Game::prepared(
        Prepared {
            rolls: Vec::new(),
            agents: Prepared::across(Seat::P0, agent(&table)),
            stand_in: agent(&table),
            scripted: false,
            hand_over: None,
            state,
            human: Seat::P0,
            stops: StopsSetting {
                full_control: true,
                ..StopsSetting::default()
            },
            table,
        },
        SessionId(1),
    )
}

fn to_human(game: &mut Game) -> PlayerView {
    loop {
        let view = game.next_view().expect("a human decision");
        match view.status {
            Status::Deciding { .. } => return view,
            Status::Thinking => {
                assert!(game.answer_by_stand_in());
            }
            Status::Playing => {}
            other => panic!("unexpected status {other:?}"),
        }
    }
}

fn answer_candidate(game: &mut Game, view: &PlayerView, pred: impl Fn(&Candidate) -> bool) {
    let Status::Deciding { decision } = &view.status else {
        panic!("expected Deciding");
    };
    let candidate = decision
        .candidates
        .iter()
        .position(|c| pred(&c.option))
        .expect("matching candidate");
    let answer = game
        .open()
        .expect("open decision")
        .answer(
            decision.id,
            vellum_session::protocol::CandidateIndex(u16::try_from(candidate).unwrap()),
        )
        .unwrap();
    game.choose(answer);
}

#[test]
fn wire_roundtrip_64bit_and_default_count() {
    let mut player = PlayerState::neutral(5_000_000_000);
    player.mana = ManaPool {
        white: 1,
        blue: 2,
        black: 3,
        red: 4,
        green: 5_000_000_000,
        colorless: 6,

        kept: false,
        snow: 0,
    };
    let roundtrip_player: PlayerState =
        serde_json::from_str(&serde_json::to_string(&player).unwrap()).unwrap();
    assert_eq!(roundtrip_player, player);

    let mut obj = ObjectView::neutral(ObjectId(1), ZoneName::Battlefield, Side::YOU);
    obj.token = true;
    obj.count = 1_000_000;
    obj.damage = 5_000_000_000;
    obj.pt = Some(PowerToughness {
        power: 5_000_000_000,
        toughness: 5_000_000_000,
    });
    obj.counters.push(CounterView {
        kind: Counter::PlusOne,
        count: 5_000_000_000,
    });
    let roundtrip_obj: ObjectView =
        serde_json::from_str(&serde_json::to_string(&obj).unwrap()).unwrap();
    assert_eq!(roundtrip_obj, obj);

    let single = ObjectView::neutral(ObjectId(2), ZoneName::Battlefield, Side::YOU);
    let json = serde_json::to_string(&single).unwrap();
    assert!(!json.contains("\"count\""));
    let roundtrip_single: ObjectView = serde_json::from_str(&json).unwrap();
    assert_eq!(roundtrip_single.count, 1);

    let spell = StackItem::Spell {
        slot: ObjectId(3),
        targets: Vec::new(),
        x: Some(5_000_000_000),
        paid: Vec::new(),
        taps_to_pay: None,
        count: 1_000_000,
    };
    assert_eq!(spell.count(), 1_000_000);
    let roundtrip_spell: StackItem =
        serde_json::from_str(&serde_json::to_string(&spell).unwrap()).unwrap();
    assert_eq!(roundtrip_spell, spell);
}

#[test]
fn wire_roundtrip_64bit_events_and_choices() {
    let events = vec![
        GameEvent::ZoneChange {
            slot: ObjectId(1),
            from: ZoneName::Nowhere,
            to: ZoneName::Battlefield,
            reason: Why::Created,
            library_top: None,
            count: 1_000_000,
        },
        GameEvent::TokensCreated {
            controller: Side::YOU,
            tokens: vec![ObjectId(1)],
            count: 1_000_000,
        },
        GameEvent::Damage {
            source: ObjectId(1),
            to: TargetRef::Player {
                player: Side::OPPONENT,
            },
            amount: 5_000_000_000,
            combat: false,
        },
        GameEvent::LifeGain {
            player: Side::YOU,
            amount: 5_000_000_000,
        },
        GameEvent::LifeLoss {
            player: Side::OPPONENT,
            amount: 5_000_000_000,
        },
        GameEvent::Mana {
            player: Side::YOU,
            source: None,
            color: Mana::Green,
            amount: 5_000_000_000,
        },
        GameEvent::Draw {
            player: Side::YOU,
            cards: 5_000_000_000,
            slots: None,
        },
    ];
    let roundtrip_events: Vec<GameEvent> =
        serde_json::from_str(&serde_json::to_string(&events).unwrap()).unwrap();
    assert_eq!(roundtrip_events, events);

    let candidate = Candidate::Number { n: 5_000_000_000 };
    let roundtrip_cand: Candidate =
        serde_json::from_str(&serde_json::to_string(&candidate).unwrap()).unwrap();
    assert_eq!(roundtrip_cand, candidate);

    let payment = Payment {
        x: Some(5_000_000_000),
        plan: None,
        taps: Vec::new(),
        cost: None,
    };
    let roundtrip_pay: Payment =
        serde_json::from_str(&serde_json::to_string(&payment).unwrap()).unwrap();
    assert_eq!(roundtrip_pay, payment);
}

fn play_to_million_tokens_batch(game: &mut Game, screen: &mut Screen) -> PlayerView {
    let view = to_human(game);
    let _ = screen.script(&view, &Heard::default());
    answer_candidate(game, &view, |c| matches!(c, Candidate::Cast { .. }));

    let view = to_human(game);
    let _ = screen.script(&view, &Heard::default());
    answer_candidate(game, &view, |c| *c == Candidate::Pass);

    let view = to_human(game);
    let _ = screen.script(&view, &Heard::default());
    answer_candidate(game, &view, |c| *c == Candidate::Pass);

    to_human(game)
}

fn declare_attack_with(game: &mut Game, view: &PlayerView, click: Click) -> PlayerView {
    let Status::Deciding { decision } = &view.status else {
        panic!("expected Declare Attackers decision");
    };
    assert_eq!(decision.kind, Kind::Attacker);
    let ClickReply::Open { prompt } = game
        .click(ClickRequest {
            decision: decision.id,
            revision: decision.prompt.revision,
            click,
        })
        .unwrap()
    else {
        panic!("Declare click should leave prompt open for Confirm");
    };
    assert!(matches!(
        game.click(ClickRequest {
            decision: decision.id,
            revision: prompt.revision,
            click: Click::Button {
                button: ButtonId::Confirm,
            },
        })
        .unwrap(),
        ClickReply::Answered
    ));
    to_human(game)
}

#[test]
fn million_tokens_view_appear_batch_and_attack_all() {
    let cards = test_cards();
    let mut game = prepare_game(cards, &MILLION_SCENARIO);
    let mut screen = Screen::default();
    let view = play_to_million_tokens_batch(&mut game, &mut screen);
    let soldiers: Vec<&ObjectView> = view
        .objects
        .iter()
        .filter(|o| o.zone == ZoneName::Battlefield && o.name.as_deref() == Some("Soldier"))
        .collect();
    assert_eq!(
        soldiers.len(),
        1,
        "1,024,000 tokens project as 1 ObjectView"
    );
    assert_eq!(soldiers[0].count, EXPECTED_TOKENS);
    assert!(!soldiers[0].summoning_sick, "the new Soldiers have haste");
    let soldier_slot = soldiers[0].slot;

    assert!(view.events.iter().any(|e| matches!(
        e,
        GameEvent::ZoneChange {
            slot,
            from: ZoneName::Nowhere,
            to: ZoneName::Battlefield,
            count,
            ..
        } if *slot == soldier_slot && *count == EXPECTED_TOKENS
    )));
    assert!(view.events.iter().any(|e| matches!(
        e,
        GameEvent::TokensCreated { count, .. } if *count == EXPECTED_TOKENS
    )));

    let script = screen.script(&view, &Heard::default());
    let appear_count = script
        .beats
        .iter()
        .flatten()
        .filter(|step| {
            matches!(
                &step.act,
                Act::Appear {
                    from: ZoneName::Nowhere,
                    object,
                    ..
                } if object.slot == soldier_slot
            )
        })
        .count();
    assert_eq!(appear_count, 1, "O(1) Appear act for batched token entry");

    assert_eq!(view.stack.len(), 1);
    assert_eq!(view.stack[0].count(), EXPECTED_TOKENS);

    // 4. Passing priority once on the batched StackEntry resolves all 500 triggers.
    answer_candidate(&mut game, &view, |c| *c == Candidate::Pass);
    let view = to_human(&mut game);
    assert!(
        view.stack.is_empty(),
        "single pass resolved the batch: stack={:?}, life={}",
        view.stack,
        view.players.you().life
    );
    assert_eq!(
        view.players.you().life,
        20 + i64::try_from(EXPECTED_TOKENS).unwrap()
    );

    // 5. Advance to Declare Attackers (pass PrecombatMain and BeginningOfCombat).
    answer_candidate(&mut game, &view, |c| *c == Candidate::Pass);
    let view = to_human(&mut game);
    answer_candidate(&mut game, &view, |c| *c == Candidate::Pass);
    let view = to_human(&mut game);
    let view = declare_attack_with(
        &mut game,
        &view,
        Click::Button {
            button: ButtonId::Auto,
        },
    );
    let attackers: Vec<&ObjectView> = view
        .objects
        .iter()
        .filter(|o| {
            o.zone == ZoneName::Battlefield
                && o.name.as_deref() == Some("Soldier")
                && matches!(o.combat, Some(Combat::Attacking { .. }))
        })
        .collect();
    assert_eq!(attackers.len(), 1, "entire stack declared in 1 step");
    assert_eq!(attackers[0].count, EXPECTED_TOKENS);
}

#[test]
fn clicking_stacked_creature_peels_one_attacker() {
    let cards = test_cards();
    let mut game = prepare_game(cards, &MILLION_SCENARIO);
    let view = to_human(&mut game);
    answer_candidate(&mut game, &view, |c| matches!(c, Candidate::Cast { .. }));
    let view = to_human(&mut game);
    answer_candidate(&mut game, &view, |c| *c == Candidate::Pass);
    let view = to_human(&mut game);
    answer_candidate(&mut game, &view, |c| *c == Candidate::Pass);
    let view = to_human(&mut game);
    answer_candidate(&mut game, &view, |c| *c == Candidate::Pass);
    let view = to_human(&mut game);
    answer_candidate(&mut game, &view, |c| *c == Candidate::Pass);
    let view = to_human(&mut game);
    answer_candidate(&mut game, &view, |c| *c == Candidate::Pass);

    let view = to_human(&mut game);
    let soldier_slot = view
        .objects
        .iter()
        .find(|o| o.zone == ZoneName::Battlefield && o.name.as_deref() == Some("Soldier"))
        .unwrap()
        .slot;
    let Status::Deciding { decision } = &view.status else {
        panic!("expected Declare Attackers decision");
    };
    assert_eq!(decision.kind, Kind::Attacker);

    let ClickReply::Open { prompt } = game
        .click(ClickRequest {
            decision: decision.id,
            revision: decision.prompt.revision,
            click: Click::On {
                on: Subject::Object { slot: soldier_slot },
            },
        })
        .unwrap()
    else {
        panic!("clicking stack should leave Declare open for Confirm");
    };
    assert!(matches!(
        game.click(ClickRequest {
            decision: decision.id,
            revision: prompt.revision,
            click: Click::Button {
                button: ButtonId::Confirm,
            },
        })
        .unwrap(),
        ClickReply::Answered
    ));

    let view = to_human(&mut game);
    let attackers: Vec<&ObjectView> = view
        .objects
        .iter()
        .filter(|o| {
            o.zone == ZoneName::Battlefield
                && o.name.as_deref() == Some("Soldier")
                && matches!(o.combat, Some(Combat::Attacking { .. }))
        })
        .collect();
    let non_attackers: Vec<&ObjectView> = view
        .objects
        .iter()
        .filter(|o| {
            o.zone == ZoneName::Battlefield
                && o.name.as_deref() == Some("Soldier")
                && o.combat.is_none()
        })
        .collect();
    assert_eq!(attackers.len(), 1);
    assert_eq!(attackers[0].count, 1);
    assert_eq!(non_attackers.len(), 1);
    let attacker = attackers[0].slot;
    assert!(view.events.contains(&GameEvent::TokenSplit {
        from: soldier_slot,
        to: attacker,
        count: 1,
    }));
    let script = view.script.as_ref().expect("the attack declaration script");
    assert!(
        script.beats.iter().any(|beat| {
            let mut steps = beat.iter();
            steps.any(|step| {
                matches!(&step.act,
                    Act::Set { fact: Fact::Object { object } }
                        if object.slot == attacker && object.count == 1 && !object.tapped
                )
            }) && steps.any(|step| {
                matches!(&step.act,
                    Act::Tap { object } if object.slot == attacker && object.tapped
                )
            })
        }),
        "the split attacker is on the table before it taps: {script}"
    );
    assert_eq!(non_attackers[0].count, EXPECTED_TOKENS - 1);
}

/// The progress badge beside "if you control 250 or more creatures" counts every token of a
/// stack, which is one object on the wire.
#[test]
fn condition_progress_counts_every_token_of_a_stack() {
    let mut game = prepare_game(test_cards(), &MUSTER_SCENARIO);
    let view = to_human(&mut game);
    answer_candidate(&mut game, &view, |c| matches!(c, Candidate::Cast { .. }));
    let soldiers = |view: &PlayerView| {
        view.objects
            .iter()
            .find(|o| o.name.as_deref() == Some("Soldier"))
            .map(|o| o.count)
    };
    let mut view = to_human(&mut game);
    while soldiers(&view).is_none() {
        answer_candidate(&mut game, &view, |c| *c == Candidate::Pass);
        view = to_human(&mut game);
    }
    assert_eq!(
        soldiers(&view),
        Some(EXPECTED_TOKENS),
        "one stack of tokens"
    );
    let watcher = view
        .objects
        .iter()
        .find(|o| o.name.as_deref() == Some("Muster Watcher"))
        .expect("the watcher stays on the battlefield");
    let [fact] = watcher.condition_progress.as_slice() else {
        panic!("one progress entry: {:?}", watcher.condition_progress);
    };
    assert_eq!((u64::from(fact.count), fact.of), (EXPECTED_TOKENS, 250));
}
