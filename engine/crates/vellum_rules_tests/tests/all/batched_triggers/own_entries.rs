//! "A creature entering under an opponent's control causes a triggered ability of that creature to
//! trigger", for a stack of identical tokens that entered together: each token's entry caused its
//! own ability only once, however many of the other tokens that ability sees.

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
