use vellum_card::effect::build::{create_tokens, you};
use vellum_engine::card::{Ability, CardDef, Face, Types};
use vellum_engine::{
    CardTable, Format, GameTable, Profile, Replay, Scratch, Seat, State, TurnStep, Zone, next,
};

use vellum_scenario::prelude::{ME, advance_to};
use vellum_scenario::{Action, P0, P1, Scenario, plays_alike_in_both_layouts};
use vellum_scenario::{Batching, LayoutComparison, plays_alike_with_batches};

static TOKEN: CardDef = vellum_card::card("Test Token", &[Face::EMPTY.types(Types::ARTIFACT)]);
static SPELL: CardDef = vellum_card::card(
    "Make Two",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&create_tokens(you(), &TOKEN, 2))])],
)
.creating(&[&TOKEN]);
static TOKEN_CARDS: CardTable = CardTable::new(&[&SPELL, &TOKEN]);

/// P0 makes two tokens in turn 1 and two more in turn 3, then plays on to turn 5. Large
/// keeps each pair as a token stack when it is made, and merges the two stacks into one
/// at cleanup or in the untap step, where Small holds four tokens in four slots.
const TOKENS_ACROSS_TURNS: Scenario = Scenario::new("token stacks across turns")
    .at(1, P0, TurnStep::PrecombatMain)
    .hand(P0, &["Make Two", "Make Two"])
    .library(P0, &["Make Two"; 4])
    .library(P1, &["Make Two"; 4])
    .actions(&[
        ME.casts("Make Two"),
        Action::Resolve,
        ME.has(Zone::Battlefield, "Test Token", 2),
        advance_to(3, TurnStep::PrecombatMain),
        ME.casts("Make Two"),
        Action::Resolve,
        ME.has(Zone::Battlefield, "Test Token", 4),
        advance_to(5, TurnStep::PrecombatMain),
        ME.has(Zone::Battlefield, "Test Token", 4),
    ]);

#[test]
fn a_game_whose_large_state_stacks_tokens_plays_alike_in_both_layouts() {
    plays_alike_in_both_layouts(&TOKEN_CARDS, &TOKENS_ACROSS_TURNS).unwrap();
}

#[test]
fn token_stacks_end_where_single_tokens_do() {
    let batching = plays_alike_with_batches(&TOKEN_CARDS, &TOKENS_ACROSS_TURNS).unwrap();
    assert_eq!(
        batching,
        Batching::Alike,
        "the Large game keeps its tokens as stacks"
    );
}

#[test]
fn a_layout_mismatch_names_the_first_decision_and_differing_state_field() {
    static CARDS: CardTable = CardTable::new(&[]);
    let table = GameTable::new(Format::constructed(), &CARDS, [&[], &[]]).unwrap();
    let mut small = State::new(&table, 0, Profile::EXACT).unwrap();
    let mut comparison = LayoutComparison::new(&small, &table);
    small.board().set_life(Seat::P0, 12);
    let step = next(&mut small, &table, &mut Scratch::new(), &mut Replay);
    let failure = comparison.check_next(&small, &step).unwrap_err();
    assert!(failure.starts_with("decision 1 in turn"));
    assert!(failure.contains("state.players"));
}
