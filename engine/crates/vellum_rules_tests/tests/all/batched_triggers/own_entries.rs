//! "A creature entering under an opponent's control causes a triggered ability of that creature to
//! trigger", for a stack of identical tokens that entered together: each token's entry caused its
//! own ability only once, however many of the other tokens that ability sees.

use vellum_card::{LayerSpec, Modification};

use super::*;

/// "Whenever a creature entering under an opponent's control causes a triggered ability of that
/// creature to trigger, you gain 1 life."
static LISTENER: CardDef = ench_card!(
    "Test Listener",
    &[
        Ability::triggered(&Trigger::own_entry_causes_a_trigger(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&gain_life(you(), 1))
    ]
)
.creating(&[&SEES_ITSELF, &SEES_EACH, &SEES_OTHERS]);
/// "When this creature enters, you gain 1 life."
static SEES_ITSELF: CardDef = creature_card!(
    "Test Self Token",
    &[Ability::triggered(&Trigger::ENTERS).effect(&gain_life(you(), 1))]
);
/// "Whenever a creature enters, you gain 1 life."
static SEES_EACH: CardDef = creature_card!(
    "Test Each Token",
    &[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::A(Filter::Types(Types::CREATURE)),
    ))
    .effect(&gain_life(you(), 1))]
);
/// "Whenever another creature enters, you gain 1 life."
static SEES_OTHERS: CardDef = creature_card!(
    "Test Other Token",
    &[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::Another(Filter::Types(Types::CREATURE)),
    ))
    .effect(&gain_life(you(), 1))]
);

static OWN_ENTRY_CARDS: CardTable =
    CardTable::new(&[&LAND, &LISTENER, &SEES_ITSELF, &SEES_EACH, &SEES_OTHERS]);
const OWN_ENTRY_DECK: &Decklist = &[(56, "Test Land"), (4, "Test Listener")];

/// Three of `token` enter together under P0, who starts at 20 life, beside P1's listener.
fn check_life(token: &'static CardDef, tokens: i64, listener: i64) {
    let (t, mut s) = large_game_of(&OWN_ENTRY_CARDS, OWN_ENTRY_DECK);
    put_card(&t, &mut s, Seat::P1, &LISTENER, Zone::Battlefield);
    create_tokens_via_rules(&t, &mut s, Seat::P0, token, 3);
    resolve_stack(&t, &mut s);
    assert_eq!(s.player(Seat::P0).life(), 20 + tokens, "{}", token.name);
    assert_eq!(s.player(Seat::P1).life(), 20 + listener, "{}", token.name);
}

#[test]
fn each_token_of_a_stack_causes_its_own_ability_once() {
    check_life(&SEES_ITSELF, 3, 3);
    check_life(&SEES_EACH, 9, 3);
    check_life(&SEES_OTHERS, 6, 0);
}

/// "Creatures your opponents control get -1/-1."
const WITHERS: Ability = Ability::static_ability(&LayerSpec {
    affected: permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
    condition: None,
    modifications: &[Modification::ModifyPt(-1, -1)],
});
/// The listener as a 1/1 creature.
static FRAIL: CardDef = creature_card!(
    "Test Frail Listener",
    &[
        Ability::triggered(&Trigger::own_entry_causes_a_trigger(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&gain_life(you(), 1))
    ]
)
.creating(&[&WITHERER, &AIMING]);
/// [`WITHERS`], and "When this creature enters, you gain 1 life."
static WITHERER: CardDef = creature_card!(
    "Test Withering Token",
    &[
        WITHERS,
        Ability::triggered(&Trigger::ENTERS).effect(&gain_life(you(), 1)),
    ]
);
/// [`WITHERS`], and "When this creature enters, put a +1/+1 counter on another target creature."
static AIMING: CardDef = creature_card!(
    "Test Aiming Token",
    &[
        WITHERS,
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &const {
                    TargetSpec {
                        other: true,
                        ..TargetSpec::permanent(Filter::Types(Types::CREATURE))
                    }
                }
            )
            .effect(&const { add_counters(target(), CounterKind::PlusOne, 1) }),
    ]
);

static FRAIL_CARDS: CardTable = CardTable::new(&[&LAND, &FRAIL, &WITHERER, &AIMING]);

/// The listener dies to the tokens before any of their abilities is put on the stack, and still
/// hears each one: both those put there as one batch and those that are set apart to choose targets.
#[test]
fn a_listener_that_died_hears_each_token_of_the_stack() {
    for (token, life) in [(&WITHERER, 23), (&AIMING, 20)] {
        let deck: &Decklist = &[(56, "Test Land"), (4, FRAIL.name)];
        let (t, mut s) = large_game_of(&FRAIL_CARDS, deck);
        put_card(&t, &mut s, Seat::P1, &FRAIL, Zone::Battlefield);
        create_tokens_via_rules(&t, &mut s, Seat::P0, token, 3);
        resolve_stack(&t, &mut s);
        assert_eq!(total_by_name(&t, &s, FRAIL.name), 0);
        assert_eq!(s.player(Seat::P0).life(), life, "{}", token.name);
        assert_eq!(s.player(Seat::P1).life(), 23, "{}", token.name);
    }
}

/// "When this creature enters, choose one — • This creature gets +1/+1 until end of turn.
/// • You gain 1 life."
static MODAL_TOKEN: CardDef = creature_card!(
    "Test Modal Token",
    &[
        Ability::triggered(&Trigger::ENTERS).choosing(&vellum_card::Modal::choose_one(&[
            vellum_card::Mode::new(
                &Effect::Modify {
                    objects: Objects::This,
                    modifications: &[Modification::ModifyPt(1, 1)],
                    duration: vellum_card::Duration::EndOfTurn,
                },
                &[],
            ),
            vellum_card::Mode::new(&gain_life(you(), 1), &[]),
        ]))
    ]
);
/// "When this creature enters, you may gain 1 life."
static ASKING_TOKEN: CardDef = creature_card!(
    "Test Asking Token",
    &[Ability::triggered(&Trigger::ENTERS).effect(&Effect::May {
        player: you(),
        effect: &gain_life(you(), 1),
    })]
);
/// A plain 1/1 creature placed after a token stack on the battlefield.
static LATER_CREATURE: CardDef =
    creature_card!("Test Later Creature", &[]).creating(&[&MODAL_TOKEN, &ASKING_TOKEN]);

/// "When this enchantment enters, target opponent gains control of this enchantment."
/// Models a targeted self-control-change trigger that `put_on_stack` peels one copy at a time.
static TARGETED_GIVE_TOKEN: CardDef = ench_card!(
    "Test Targeted Give Token",
    &[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&Effect::Modify {
            objects: Objects::This,
            modifications: &[Modification::ControlBy(
                &vellum_card::effect::build::target_player(),
            )],
            duration: Duration::Indefinite,
        })]
);

/// "When this enchantment enters, an opponent gains control of this enchantment.
/// When you gain control of this enchantment from another player, you may gain 1 life."
static LISTENED_GIVE_TOKEN: CardDef = ench_card!(
    "Test Listened Give Token",
    &[
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::Modify {
            objects: Objects::This,
            modifications: &[Modification::ControlBy(&Players::EachOpponent)],
            duration: Duration::Indefinite,
        }),
        Ability::triggered(&Trigger::control_changes(
            vellum_card::Subject::This,
            Players::You,
            Players::EachOpponent,
        ))
        .effect(&Effect::May {
            player: you(),
            effect: &gain_life(you(), 1),
        }),
    ]
);

static GIVE_CREATOR: CardDef = creature_card!("Test Give Creator", &[])
    .creating(&[&TARGETED_GIVE_TOKEN, &LISTENED_GIVE_TOKEN]);

static SPLIT_ORDER_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &MODAL_TOKEN,
    &ASKING_TOKEN,
    &LATER_CREATURE,
    &TARGETED_GIVE_TOKEN,
    &LISTENED_GIVE_TOKEN,
    &GIVE_CREATOR,
]);

#[test]
fn modal_triggered_ability_splits_one_token_per_copy() {
    let deck: &Decklist = &[(56, "Test Land"), (4, LATER_CREATURE.name)];
    let (t, mut s) = large_game_of(&SPLIT_ORDER_CARDS, deck);
    create_tokens_via_rules(&t, &mut s, Seat::P0, &MODAL_TOKEN, 3);
    // Choose mode 0 (+1/+1) for the first trigger and mode 1 (gain 1 life) for the other two.
    let mut modes = [0usize, 1, 1].into_iter();
    let mut x = Scratch::new();
    while !s.stack().is_empty() || !s.triggers().is_empty() {
        match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(d) => {
                let choice = if d.kind == DecisionKind::Mode {
                    let pick = modes.next().expect("three mode choices");
                    options(&d)
                        .position(|opt| opt == Opt::numbered(pick as u16))
                        .expect("mode option")
                } else {
                    0
                };
                apply(&mut s, &t, &mut x, &mut Replay, Choice(choice as u16));
            }
            Step::Over(o) => panic!("unexpected end of the game: {o:?}"),
        }
    }
    let _ = decide(&t, &mut s);
    let mut powers: Vec<i64> = s
        .battlefield()
        .iter()
        .filter(|&&sl| s.definition_name(&t, sl) == MODAL_TOKEN.name)
        .flat_map(|&sl| std::iter::repeat_n(s.power(&t, sl), s.multiplicity(sl) as usize))
        .collect();
    powers.sort_unstable();
    assert_eq!(powers, vec![1, 1, 2]);
    assert_eq!(s.player(Seat::P0).life(), 22);
}

#[test]
fn part_one_token_keeps_battlefield_order_before_later_creatures() {
    let deck: &Decklist = &[(56, "Test Land"), (4, LATER_CREATURE.name)];
    let (t, mut s) = large_game_of(&SPLIT_ORDER_CARDS, deck);
    create_tokens_via_rules(&t, &mut s, Seat::P0, &ASKING_TOKEN, 2);
    let later = put_card(&t, &mut s, Seat::P0, &LATER_CREATURE, Zone::Battlefield);
    // Resolve the first trigger so `part_one_token` splits one token off the stack.
    let mut x = Scratch::new();
    loop {
        match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(d) => {
                if d.kind == DecisionKind::YesNo {
                    let no = options(&d)
                        .position(|opt| opt == Opt::No)
                        .expect("No option");
                    apply(&mut s, &t, &mut x, &mut Replay, Choice(no as u16));
                    break;
                }
                apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
            }
            Step::Over(o) => panic!("unexpected end of the game: {o:?}"),
        }
    }
    assert_eq!(s.battlefield().last().copied(), Some(later));
}

#[test]
fn targeted_self_control_trigger_moves_every_stacked_token() {
    let deck: &Decklist = &[(56, "Test Land"), (4, GIVE_CREATOR.name)];
    let (t, mut s) = large_game_of(&SPLIT_ORDER_CARDS, deck);
    create_tokens_via_rules(&t, &mut s, Seat::P0, &TARGETED_GIVE_TOKEN, 3);
    let mut x = Scratch::new();
    while !s.stack().is_empty() || !s.triggers().is_empty() {
        match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(_) => apply(&mut s, &t, &mut x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("unexpected end of the game: {o:?}"),
        }
    }
    let _ = decide(&t, &mut s);
    let p1_count: u64 = s
        .battlefield()
        .iter()
        .filter(|&&sl| {
            s.definition_name(&t, sl) == TARGETED_GIVE_TOKEN.name && s.controller(sl) == Seat::P1
        })
        .map(|&sl| s.multiplicity(sl))
        .sum();
    assert_eq!(p1_count, 3);
}

#[test]
fn control_change_trigger_splits_self_control_batch() {
    let deck: &Decklist = &[(56, "Test Land"), (4, GIVE_CREATOR.name)];
    let (t, mut s) = large_game_of(&SPLIT_ORDER_CARDS, deck);
    create_tokens_via_rules(&t, &mut s, Seat::P0, &LISTENED_GIVE_TOKEN, 3);
    let mut x = Scratch::new();
    let mut p0_counts_at_prompts = Vec::new();
    while !s.stack().is_empty() || !s.triggers().is_empty() {
        match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(d) => {
                if d.kind == DecisionKind::YesNo {
                    let p0_count: u64 = s
                        .battlefield()
                        .iter()
                        .filter(|&&sl| {
                            s.definition_name(&t, sl) == LISTENED_GIVE_TOKEN.name
                                && s.controller(sl) == Seat::P0
                        })
                        .map(|&sl| s.multiplicity(sl))
                        .sum();
                    p0_counts_at_prompts.push(p0_count);
                    let yes = options(&d)
                        .position(|opt| opt == Opt::Yes)
                        .expect("Yes option");
                    apply(&mut s, &t, &mut x, &mut Replay, Choice(yes as u16));
                } else {
                    apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
                }
            }
            Step::Over(o) => panic!("unexpected end of the game: {o:?}"),
        }
    }
    let _ = decide(&t, &mut s);
    assert_eq!(p0_counts_at_prompts, vec![2, 1, 0]);
    assert_eq!(s.player(Seat::P1).life(), 23);
    let p1_count: u64 = s
        .battlefield()
        .iter()
        .filter(|&&sl| {
            s.definition_name(&t, sl) == LISTENED_GIVE_TOKEN.name && s.controller(sl) == Seat::P1
        })
        .map(|&sl| s.multiplicity(sl))
        .sum();
    assert_eq!(p1_count, 3);
}
