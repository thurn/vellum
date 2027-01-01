//! Three alike tokens whose abilities resolve, once with a slot between them and once with a slot
//! each. Whatever an ability does, the two games come to the same. Every effect that acts on a whole
//! stack at once ([`vellum_card::OnAStack`]) is here, and some of those that act on one token at a time.

use vellum_card::DamageInstruction;
use vellum_card::effect::build::{
    exile, for_each_object, if_then, may, modify, sacrifice, sequence, unless,
};
use vellum_card::{Cost, CostPart, Keywords, Modification};

use super::*;

const THIS: Objects = Objects::This;
const EACH: Objects = Objects::Each;
const CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));
const ARTIFACT_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::Types(Types::ARTIFACT)),
);
const BIGGER: &[Modification] = &[Modification::ModifyPt(1, 1)];

static RELIC_TOKEN: CardDef = CardDef {
    name: "Test Relic Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever a player loses life, you gain 1 life." It counts the events.
static LOSS_WATCHER: CardDef = ench_card!(
    "Test Loss Watcher",
    &[Ability::triggered(&Trigger::loses_life(Players::EachPlayer)).effect(&gain_life(you(), 1))],
);

/// "Whenever one or more creatures enter, you gain 1 life."
static CROWD_WATCHER: CardDef = ench_card!(
    "Test Crowd Watcher",
    &[Ability::triggered(
        &Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::Types(Types::CREATURE)),
        )
        .batched()
    )
    .effect(&gain_life(you(), 1))],
);

/// "Whenever a creature becomes tapped, put a +1/+1 counter on it and you gain 1 life."
static TAP_WATCHER: CardDef = ench_card!(
    "Test Tap Watcher",
    &[Ability::triggered(&Trigger::of(
        TriggerEvent::BecomesTapped,
        Subject::A(Filter::Types(Types::CREATURE)),
    ))
    .effect(&sequence(&[
        add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
        gain_life(you(), 1),
    ]))],
);

/// "Whenever a creature you control deals damage to a creature, you gain 1 life."
static DAMAGE_WATCHER: CardDef = ench_card!(
    "Test Damage Watcher",
    &[Ability::triggered(
        &const {
            Trigger::deals_damage(
                Subject::A(CREATURE_YOU_CONTROL),
                vellum_card::Dealing::Any,
                vellum_card::DealtTo::Permanent(&Filter::Types(Types::CREATURE)),
            )
        }
    )
    .effect(&gain_life(you(), 1))],
);

/// What a game came to: both life totals, the cards in P0's hand and library, and each permanent of
/// the tokens' kinds, one row for each token.
type Outcomes = (i64, i64, usize, usize, Vec<String>);

/// Creates three of `token` beside `beside`, has `relics` artifacts enter at once, and resolves
/// everything. A question of yes or no is answered yes, no, yes and so on.
fn play(
    token: &'static CardDef,
    beside: &[&'static CardDef],
    relics: u64,
    slot_each: bool,
) -> Outcomes {
    let maker: &'static CardDef = Box::leak(Box::new(CardDef {
        tokens: Box::leak(Box::new([token, &RELIC_TOKEN, &SOLDIER_TOKEN])),
        ..ench_card!("Test Maker", &[])
    }));
    let mut cards = vec![&LAND, maker];
    cards.extend(beside);
    let mut deck = vec![(40, "Test Land"), (4, "Test Maker")];
    deck.extend(beside.iter().map(|card| (4, card.name)));
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new(Box::leak(
        cards.into_boxed_slice(),
    ))));
    let (mut t, mut s) = large_game_of(table, &deck);
    if slot_each {
        t = t.without_batches();
    }
    let p0 = Seat::P0;
    for card in beside {
        put_card(&t, &mut s, p0, card, Zone::Battlefield);
    }
    create_tokens_via_rules(&t, &mut s, p0, token, 3);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    let slots = (s.battlefield().iter())
        .filter(|&&slot| s.definition_name(&t, slot) == token.name)
        .count();
    assert_eq!(slots, if slot_each { 3 } else { 1 }, "{}", token.name);
    create_tokens_via_rules(&t, &mut s, p0, &RELIC_TOKEN, relics);
    let _ = decide(&t, &mut s);
    let mut x = Scratch::new();
    let mut yes = true;
    while !s.stack().is_empty() || !s.triggers().is_empty() {
        match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(d) => {
                let choice = if d.kind == DecisionKind::YesNo {
                    let wanted = if yes { Opt::Yes } else { Opt::No };
                    yes = !yes;
                    options(&d).position(|opt| opt == wanted).unwrap()
                } else {
                    0
                };
                apply(&mut s, &t, &mut x, &mut Replay, Choice(choice as u16));
            }
            Step::Over(o) => panic!("unexpected end of the game: {o:?}"),
        }
    }
    let _ = decide(&t, &mut s);
    let mut rows = Vec::new();
    for &slot in s.battlefield() {
        let name = s.definition_name(&t, slot);
        for _ in 0..s.multiplicity(slot) {
            rows.push(format!(
                "{name} {}/{} tapped {} counters {}",
                s.power(&t, slot),
                s.toughness(&t, slot),
                s.object(slot).is_tapped(),
                s.counters_of(slot, CounterKind::PlusOne),
            ));
        }
    }
    rows.sort_unstable();
    (
        s.player(p0).life(),
        s.player(Seat::P1).life(),
        s.hand_by_definition(p0).len(),
        s.library(p0).len(),
        rows,
    )
}

/// A 1/9 creature token with lifelink, "whenever an artifact enters, [effect]" and the abilities after it.
macro_rules! acting {
    ($name:expr, $effect:expr $(, $more:expr)* $(,)?) => {
        &const {
            CardDef {
                tokens: &[&SOLDIER_TOKEN],
                faces: &[Face {
                    types: Types::CREATURE,
                    power: Some(1),
                    toughness: Some(9),
                    keywords: Keywords::LIFELINK,
                    abilities: &[
                        Ability::triggered(&ARTIFACT_ENTERS).effect(&const { $effect })
                        $(, $more)*
                    ],
                    has_mana_cost: true,
                    ..Face::EMPTY
                }],
                ..creature_card!($name, &[])
            }
        }
    };
}

/// Checks each of `tokens` with each number of artifacts up to `most` entering at once.
fn come_to_the_same(tokens: &[&'static CardDef], beside: &[&'static CardDef], most: u64) {
    let mut differ = Vec::new();
    for &token in tokens {
        for relics in 1..=most {
            let shared = play(token, beside, relics, false);
            let apart = play(token, beside, relics, true);
            if shared != apart {
                differ.push(format!(
                    "{} with {relics}:\n  one slot  {shared:?}\n  a slot each {apart:?}",
                    token.name
                ));
            }
        }
    }
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}

const ACTING: &[&CardDef] = &[
    acting!("Test Copier", create_copy(you(), THIS)),
    acting!("Test Gainer", gain_life(you(), 1)),
    acting!("Test Loser", lose_life(Players::EachOpponent, 1)),
    acting!("Test Drawer", draw(you(), 1)),
    acting!("Test Miller", mill(you(), 1)),
    acting!("Test Recruiter", create_tokens(you(), &SOLDIER_TOKEN, 1)),
    acting!(
        "Test Drainer",
        sequence(&const { [lose_life(Players::EachOpponent, 1), gain_life(you(), 1),] })
    ),
    acting!("Test Tapper", Effect::Tap(THIS)),
    acting!(
        "Test Tap Twice",
        sequence(&const { [Effect::Tap(THIS), Effect::Untap(THIS)] })
    ),
    acting!("Test Grower", add_counters(THIS, CounterKind::PlusOne, 1)),
    acting!("Test Pumper", modify(THIS, BIGGER, Duration::EndOfTurn)),
    acting!("Test Destroyer", destroy(THIS)),
    acting!("Test Exiler", exile(THIS)),
    acting!("Test Airbender", Effect::Airbend(THIS)),
    acting!("Test Quitter", sacrifice(THIS)),
    acting!(
        "Test Tap All",
        for_each_object(CREATURES, &Effect::Tap(EACH))
    ),
    acting!(
        "Test Tap And Untap All",
        for_each_object(
            CREATURES,
            &const { sequence(&const { [Effect::Tap(EACH), Effect::Untap(EACH)] }) },
        )
    ),
    acting!(
        "Test Grow All",
        for_each_object(
            CREATURES,
            &const { add_counters(EACH, CounterKind::PlusOne, 1) },
        )
    ),
    acting!(
        "Test Pump All",
        for_each_object(
            CREATURES,
            &const { modify(EACH, BIGGER, Duration::EndOfTurn) },
        )
    ),
    acting!(
        "Test Gain For Each",
        for_each_object(CREATURES, &const { gain_life(you(), 1) })
    ),
    acting!(
        "Test Grow This For Each",
        for_each_object(
            CREATURES,
            &const { add_counters(THIS, CounterKind::PlusOne, 1) },
        )
    ),
    // Once the first token has left, the condition has changed for the next.
    acting!(
        "Test Quit While Three",
        if_then(
            Condition::Compare(
                Amount::Count(&CREATURES),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            &const { sacrifice(THIS) },
        )
    ),
    acting!(
        "Test All Deal Damage",
        Effect::Damage(DamageInstruction::DealDamageFrom {
            from: CREATURES,
            to: &vellum_card::Recipients::Both(Players::EachOpponent, CREATURES),
            amount: Amount::Fixed(1),
        })
    ),
    acting!("Test Damage", deal_damage_to(Players::EachOpponent, 1)),
];

/// What these come to depends on which token's ability is next, or on who answers what. With one
/// artifact the abilities of alike tokens differ in no way.
const IN_ANY_ORDER: &[&CardDef] = &[
    acting!(
        "Test Tap Unless",
        unless(
            &Effect::Tap(THIS),
            you(),
            Cost::of_parts(&const { [CostPart::Life(2)] }),
        )
    ),
    acting!(
        "Test May Quit",
        sequence(
            &const {
                [
                    may(you(), &const { sacrifice(THIS) }),
                    if_then(
                        Condition::Did,
                        &const { create_tokens(you(), &SOLDIER_TOKEN, 1) },
                    ),
                ]
            }
        )
    ),
    acting!(
        "Test May Grow",
        may(
            you(),
            &const { add_counters(THIS, CounterKind::PlusOne, 1) }
        )
    ),
    acting!(
        "Test Grow By Power",
        Effect::AddCounters {
            objects: THIS,
            kind: CounterKind::PlusOne,
            count: Amount::Greatest(vellum_card::Stat::Power, &CREATURES),
        }
    ),
];

#[test]
fn a_stack_of_three_acts_as_three_tokens() {
    come_to_the_same(ACTING, &[], 2);
    come_to_the_same(IN_ANY_ORDER, &[], 1);
}

/// "Whenever a player loses life" triggers for each loss, and "whenever one or more creatures enter"
/// for each time that some do.
#[test]
fn a_permanent_that_counts_events_counts_one_for_each_token() {
    come_to_the_same(ACTING, &[&LOSS_WATCHER], 2);
    come_to_the_same(IN_ANY_ORDER, &[&LOSS_WATCHER], 1);
    come_to_the_same(ACTING, &[&CROWD_WATCHER], 2);
    come_to_the_same(IN_ANY_ORDER, &[&CROWD_WATCHER], 1);
    come_to_the_same(ACTING, &[&TAP_WATCHER], 2);
    come_to_the_same(IN_ANY_ORDER, &[&TAP_WATCHER], 1);
    come_to_the_same(ACTING, &[&DAMAGE_WATCHER], 2);
    come_to_the_same(IN_ANY_ORDER, &[&DAMAGE_WATCHER], 1);
}

/// Three tokens that are sacrificed one after the other see only those die that go before them.
#[test]
fn tokens_that_leave_in_turn_do_not_see_each_other_leave_at_once() {
    const ANOTHER_DIES: Trigger = Trigger::of(
        TriggerEvent::Dies,
        Subject::Another(Filter::Types(Types::CREATURE)),
    );
    come_to_the_same(
        &[acting!(
            "Test Mourner",
            sacrifice(THIS),
            Ability::triggered(&ANOTHER_DIES).effect(&const { gain_life(you(), 1) }),
        )],
        &[],
        1,
    );
}

/// A game in which the abilities of three "whenever an artifact enters, put a +1/+1 counter on this
/// creature" tokens in one slot are on the stack for each of two artifacts, and P1 may respond.
fn growers_waiting() -> (GameTable, State<Large>, LargeSlot) {
    static MAKER: CardDef = CardDef {
        tokens: &[GROWER, &RELIC_TOKEN],
        ..ench_card!("Test Grower Maker", &[])
    };
    static CARDS: CardTable = CardTable::new(&[&LAND, &MAKER, &STIFLE]);
    let (t, mut s) = large_game_of(
        &CARDS,
        &[
            (40, "Test Land"),
            (4, "Test Grower Maker"),
            (4, "Test Stifle"),
        ],
    );
    let p0 = Seat::P0;
    put_card(&t, &mut s, Seat::P1, &STIFLE, Zone::Hand);
    create_tokens_via_rules(&t, &mut s, p0, GROWER, 3);
    create_tokens_via_rules(&t, &mut s, p0, &RELIC_TOKEN, 1);
    create_tokens_via_rules(&t, &mut s, p0, &RELIC_TOKEN, 1);
    let _ = decide_priority_of(&t, &mut s, Seat::P1);
    assert_eq!(copies(&s), [3, 3]);
    let stack = (s.battlefield().iter().copied())
        .find(|&slot| s.multiplicity(slot) == 3)
        .unwrap();
    (t, s, stack)
}

const GROWER: &CardDef = acting!(
    "Test Waiting Grower",
    add_counters(THIS, CounterKind::PlusOne, 1)
);

/// How many copies of an ability each entry of the stack stands for.
fn copies(s: &State<Large>) -> Vec<u64> {
    s.stack().iter().map(|entry| entry.batch.count()).collect()
}

/// One of three tokens leaves their slot and the battlefield while the abilities of all three wait.
/// Its own abilities go with it, and each of the others still resolves for its own token.
#[test]
fn a_token_that_leaves_takes_its_waiting_abilities_along() {
    let (t, mut s, stack) = growers_waiting();
    let mut sink = vellum_kernel::event::Sink::off();
    let one = s.split_token_stack(&mut sink, stack, 1).unwrap();
    s.move_object(
        &mut sink,
        one,
        Zone::Graveyard,
        vellum_kernel::zone::Place::Top,
    )
    .unwrap();
    resolve_stack(&t, &mut s);
    let counters: Vec<_> = (s.battlefield().iter())
        .filter(|&&slot| s.definition_name(&t, slot) == GROWER.name)
        .flat_map(|&slot| {
            let counters = s.counters_of(slot, CounterKind::PlusOne);
            (0..s.multiplicity(slot)).map(move |_| counters)
        })
        .collect();
    assert_eq!(counters, [2, 2]);
}

/// A token that leaves its slot sets its copies apart, in entries above the rest of theirs, which
/// moves every entry above. Whoever holds a place finds the same entry again.
#[test]
fn an_entry_is_found_again_after_a_split_below_it() {
    let (_, mut s, stack) = growers_waiting();
    let before = s.stack_places();
    s.split_token_stack(&mut vellum_kernel::event::Sink::off(), stack, 1)
        .unwrap();
    assert_eq!(copies(&s), [2, 1, 2, 1]);
    assert_eq!(
        [0, 1].map(|place| s.stack_place_since(&before, place)),
        [0, 2]
    );
}

/// "Another target creature gets a counter" and "you gain 1 life" of three tokens wait together.
/// Whichever its player puts on the stack first, all six resolve, each for its own token.
#[test]
fn two_abilities_of_a_stack_wait_together() {
    const OTHERS: TargetSpec = TargetSpec {
        other: true,
        ..TargetSpec::permanent(Filter::Types(Types::CREATURE))
    };
    const TWICE: &CardDef = acting!(
        "Test Twice",
        gain_life(you(), 1),
        Ability::triggered(&ARTIFACT_ENTERS)
            .target(&OTHERS)
            .effect(&const { add_counters(target(), CounterKind::PlusOne, 1) }),
    );
    let (life, .., rows) = play(TWICE, &[], 1, false);
    let counters: u32 = (rows.iter())
        .filter(|row| row.starts_with(TWICE.name))
        .map(|row| row.rsplit(' ').next().unwrap().parse::<u32>().unwrap())
        .sum();
    assert_eq!((life, counters), (23, 3));
}

/// Toxic is about the damage that each token deals, so toxic tokens share a slot.
#[test]
fn toxic_tokens_share_a_slot() {
    let _ = play(
        acting!("Test Mite", gain_life(you(), 1), Ability::toxic(1)),
        &[],
        1,
        false,
    );
}
