//! Triggers on damage that not every token of a stack deals alike: one token deals it by its own
//! ability, or a shield prevents some of what they deal together.

use vellum_card::DamageInstruction;
use vellum_card::effect::build::{prevent_next_damage, this};
use vellum_card::{Dealing, DealtTo, Recipients};

use super::*;

const ARTIFACT_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::Types(Types::ARTIFACT)),
);
const YOURS: Subject = Subject::A(Filter::Whose(&Players::You));
const THAT_MUCH: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::Carried,
};

static RELIC_TOKEN: CardDef = CardDef {
    name: "Test Relic Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A 1/1 with "When this creature enters, it deals 1 damage to each opponent" and "Whenever this
/// creature deals damage, you gain 10 life."
static ROGUE_TOKEN: CardDef = creature_card!(
    "Test Rogue Token",
    &[
        Ability::triggered(&Trigger::of(TriggerEvent::Enters, Subject::This)).effect(
            &Effect::Damage(DamageInstruction::DealDamageFrom {
                from: this(),
                to: &Recipients::Players(Players::EachOpponent),
                amount: Amount::Fixed(1),
            })
        ),
        Ability::triggered(
            &const { Trigger::deals_damage(Subject::This, Dealing::Any, DealtTo::Anything) }
        )
        .effect(&gain_life(you(), 10)),
    ],
);

/// A 2/2.
static BRUTE_TOKEN: CardDef = CardDef {
    name: "Test Brute Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// An enchantment with one triggered ability.
macro_rules! watcher {
    ($name:expr, $trigger:expr, $effect:expr) => {
        CardDef {
            tokens: &[&ROGUE_TOKEN, &BRUTE_TOKEN, &RELIC_TOKEN],
            ..ench_card!(
                $name,
                &[Ability::triggered(&const { $trigger }).effect(&$effect)]
            )
        }
    };
}

static ONE_TO_PLAYER: CardDef = watcher!(
    "Test One To Player",
    Trigger::deals_exactly_to_player(YOURS, 1, Players::EachOpponent),
    gain_life(you(), 1)
);
static TWO_TO_PLAYER: CardDef = watcher!(
    "Test Two To Player",
    Trigger::deals_exactly_to_player(YOURS, 2, Players::EachOpponent),
    gain_life(you(), 1)
);
static TWO_TO_ANY: CardDef = watcher!(
    "Test Two To Any",
    Trigger::deals_exactly_to_any(YOURS, 2),
    gain_life(you(), 1)
);
static TWO_OR_MORE: CardDef = watcher!(
    "Test Two Or More",
    Trigger::deals_at_least(YOURS, 2),
    gain_life(you(), 1)
);
static TWO_OR_MORE_TO_PLAYER: CardDef = watcher!(
    "Test Two Or More To Player",
    Trigger::deals_at_least_to_player(YOURS, 2),
    gain_life(you(), 1)
);
/// "Whenever a source you control deals damage to an opponent, you gain that much life."
static DEALS: CardDef = watcher!(
    "Test Deals",
    Trigger::deals_damage(YOURS, Dealing::Any, DealtTo::Player).whose(Players::EachOpponent),
    THAT_MUCH
);
/// The same, as an opponent sees it: "Whenever an opponent is dealt damage by a source".
static DEALS_TO: CardDef = watcher!(
    "Test Deals To",
    Trigger::deals_damage_to(Subject::A(Filter::Any), Players::EachOpponent, false),
    THAT_MUCH
);
/// "Whenever an opponent is dealt damage, you gain 1 life."
static IS_DEALT: CardDef = watcher!(
    "Test Is Dealt",
    Trigger::player_dealt_damage(Players::EachOpponent, false),
    gain_life(you(), 1)
);
/// "Whenever an artifact enters, prevent the next 1 damage that would be dealt to each opponent
/// this turn."
static SHIELD: CardDef = watcher!(
    "Test Shield",
    ARTIFACT_ENTERS,
    prevent_next_damage(Recipients::Players(Players::EachOpponent), 1)
);
/// "Whenever an artifact enters, each creature you control deals 2 damage to each opponent."
static VOLLEY: CardDef = watcher!(
    "Test Volley",
    ARTIFACT_ENTERS,
    Effect::Damage(DamageInstruction::DealDamageFrom {
        from: permanents(CREATURE_YOU_CONTROL),
        to: &Recipients::Players(Players::EachOpponent),
        amount: Amount::Fixed(2),
    })
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ONE_TO_PLAYER,
    &TWO_TO_PLAYER,
    &TWO_TO_ANY,
    &TWO_OR_MORE,
    &TWO_OR_MORE_TO_PLAYER,
    &DEALS,
    &DEALS_TO,
    &IS_DEALT,
    &SHIELD,
    &VOLLEY,
]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (2, "Test One To Player"),
    (2, "Test Two To Player"),
    (2, "Test Two To Any"),
    (2, "Test Two Or More"),
    (2, "Test Two Or More To Player"),
    (2, "Test Deals"),
    (2, "Test Deals To"),
    (2, "Test Is Dealt"),
    (2, "Test Shield"),
    (2, "Test Volley"),
];

fn lives(s: &State<Large>) -> (i64, i64) {
    (s.player(Seat::P0).life(), s.player(Seat::P1).life())
}

/// Answers decisions, attacking with whatever can, until `done`.
fn play_until(t: &GameTable, s: &mut State<Large>, done: impl Fn(&State<Large>) -> bool) {
    let mut x = Scratch::new();
    while !done(s) {
        match next(s, t, &mut x, &mut Replay) {
            Step::Decide(d) => {
                let attack = options(&d).position(|opt| matches!(opt, Opt::Attack { .. }));
                let pass = options(&d).position(|opt| opt == Opt::Pass);
                let answer = attack.or(pass).unwrap_or(0);
                apply(s, t, &mut x, &mut Replay, Choice(answer as u16));
            }
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }
}

/// Both life totals after three alike 2/2 tokens of P0's attack P1 beside `watcher`, with 1 of
/// their damage prevented.
fn after_combat(watcher: &'static CardDef) -> (i64, i64) {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    for card in [watcher, &SHIELD] {
        put_card(&t, &mut s, Seat::P0, card, Zone::Battlefield);
    }
    create_tokens_via_rules(&t, &mut s, Seat::P0, &BRUTE_TOKEN, 3);
    let _ = decide(&t, &mut s);
    let main =
        |s: &State<Large>| s.turn().number() == 4 && s.turn().step() == TurnStep::PrecombatMain;
    play_until(&t, &mut s, main);
    assert_eq!(slots_by_name(&t, &s, BRUTE_TOKEN.name), 1, "one stack");
    let before = lives(&s);
    create_tokens_via_rules(&t, &mut s, Seat::P0, &RELIC_TOKEN, 1);
    play_until(&t, &mut s, |s| {
        s.turn().number() > 4 || s.turn().step() == TurnStep::PostcombatMain
    });
    let after = lives(&s);
    (after.0 - before.0, after.1 - before.1)
}

/// The change of both life totals as three alike 2/2 tokens each deal 2 damage to P1 at once by an
/// effect beside `watcher`, with 1 of it prevented.
fn after_volley(watcher: &'static CardDef) -> (i64, i64) {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    create_tokens_via_rules(&t, &mut s, Seat::P0, &BRUTE_TOKEN, 3);
    for card in [watcher, &SHIELD] {
        put_card(&t, &mut s, Seat::P0, card, Zone::Battlefield);
    }
    create_tokens_via_rules(&t, &mut s, Seat::P0, &RELIC_TOKEN, 1);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    put_card(&t, &mut s, Seat::P0, &VOLLEY, Zone::Battlefield);
    // The shield of a second artifact is on top of the volley or below it, so there is only one.
    let shield = *(s.battlefield().iter())
        .find(|&&slot| s.card_def(&t, slot).is_some_and(|c| c.name == SHIELD.name))
        .unwrap();
    s.move_object(
        &mut vellum_kernel::event::Sink::off(),
        shield,
        Zone::Graveyard,
        vellum_kernel::zone::Place::Top,
    )
    .unwrap();
    create_tokens_via_rules(&t, &mut s, Seat::P0, &RELIC_TOKEN, 1);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    let after = lives(&s);
    (after.0 - 20, after.1 - 20)
}

/// Two alike tokens enter in one stack, and the ability of each has that token alone deal 1
/// damage. Each of the two instances of damage triggers an ability once, not once for each token.
#[test]
fn one_token_of_a_stack_that_deals_damage_is_one_source() {
    for (watcher, gained) in [
        (&ONE_TO_PLAYER, 2),
        (&DEALS, 2),
        (&DEALS_TO, 2),
        (&IS_DEALT, 2),
        (&TWO_TO_PLAYER, 0),
        (&TWO_OR_MORE, 0),
    ] {
        let (t, mut s) = large_game_of(&CARDS, DECK);
        put_card(&t, &mut s, Seat::P0, watcher, Zone::Battlefield);
        create_tokens_via_rules(&t, &mut s, Seat::P0, &ROGUE_TOKEN, 2);
        let _ = decide(&t, &mut s);
        resolve_stack(&t, &mut s);
        // "Whenever this creature deals damage" of each token gains 10.
        assert_eq!(lives(&s), (40 + gained, 18), "{}", watcher.name);
    }
}

/// CR 510.2 has all combat damage dealt at once, and each attacking token is a source of its own: with
/// 1 of the 6 damage prevented, two of them dealt 2 and one dealt 1.
#[test]
fn a_shield_takes_combat_damage_from_one_token_of_a_stack() {
    for (watcher, gained) in [
        (&TWO_TO_ANY, 2),
        (&TWO_TO_PLAYER, 2),
        (&TWO_OR_MORE, 2),
        (&TWO_OR_MORE_TO_PLAYER, 2),
        (&ONE_TO_PLAYER, 1),
        (&DEALS, 5),
        (&DEALS_TO, 5),
        (&IS_DEALT, 1),
    ] {
        assert_eq!(after_combat(watcher), (gained, -5), "{}", watcher.name);
    }
}

#[test]
fn a_shield_takes_an_effects_damage_from_one_token_of_a_stack() {
    for (watcher, gained) in [
        (&TWO_TO_ANY, 2),
        (&TWO_TO_PLAYER, 2),
        (&TWO_OR_MORE, 2),
        (&ONE_TO_PLAYER, 1),
        (&DEALS, 5),
        (&DEALS_TO, 5),
        (&IS_DEALT, 1),
    ] {
        assert_eq!(after_volley(watcher), (gained, -5), "{}", watcher.name);
    }
}
