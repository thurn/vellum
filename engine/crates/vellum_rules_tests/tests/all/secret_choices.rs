//! A creature type or an opponent chosen in secret (`ChoiceEffect::ChooseSecretly`,
//! `ChoiceEffect::RememberOpponentSecretly`): only the player who chose it
//! can read or reveal it, and nothing else about the game tells another player what it is.

use vellum_card::prelude::{cards_in, each_player, return_to_battlefield};
use vellum_card::{ChoiceEffect, ChosenKind, CostPart, Filter};

use crate::facade::bitboard::Bitboard;
use crate::facade::card::{Ability, CardDef, Cost, Effect, Face, Purpose, Subtype, Types};
use crate::facade::continuous::layers;
use crate::facade::ids::Seat;
use crate::facade::replacement::event::{self, Reason, Sink};
use crate::facade::rng::SplitMix64;
use crate::facade::scratch::Scratch;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, GameTable, Large, Observation, Opt, Profile, Replay,
    State, Step, apply, next,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::format::Format;

use super::events::put;

const TYPES: &[Subtype] = &[Subtype::Human, Subtype::Merfolk, Subtype::Goblin];

/// "When this enchantment enters, secretly choose Human, Merfolk, or Goblin." and "Reveal the
/// creature type you chose: Draw a card."
static SECRET: CardDef = CardDef {
    name: "Test Secret",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::spell().effect(&Effect::Choice(ChoiceEffect::ChooseSecretly {
                kind: ChosenKind::CreatureType,
                among: TYPES,
            })),
            Ability::activated(Cost::of_parts(&[CostPart::REVEAL_CHOICE]))
                .effect(&vellum_card::prelude::draw(vellum_card::Players::You, 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&SECRET]);

fn game() -> (GameTable, State) {
    let deck: &[(u8, &str)] = &[(8, "Test Secret")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut s = State::new(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    (t, s)
}

fn value(t: &GameTable, subtype: Subtype) -> ChosenValue {
    let number = (t.subtypes().creature_types()).find_map(|(n, s)| (s == subtype).then_some(n));
    ChosenValue::CreatureType(Some(number.expect("the game numbers what the card offers")))
}

/// The player who chose sees the value, and the other sees that nothing is remembered. A state
/// dealt for that other player holds each of the types the card offers at some time.
#[test]
fn only_the_player_who_chose_knows_a_secret_choice() {
    let (t, mut s) = game();
    let mut x = Scratch::new();
    let slot = put(&t, &mut s, &mut x, Seat::P0, "Test Secret");
    let goblin = value(&t, Subtype::Goblin);
    s.choose_secretly(slot, goblin, Seat::P0).unwrap();
    assert_eq!(s.chosen(slot), None, "no public choice");
    assert_eq!(s.secret_choice(Seat::P0, slot), Some(goblin));
    assert_eq!(s.secret_choice(Seat::P1, slot), None);

    let (mine, theirs) = (
        Observation::new(&s, Seat::P0),
        Observation::new(&s, Seat::P1),
    );
    assert_eq!(mine.secret_choice(slot), Some(goblin));
    assert_eq!(theirs.secret_choice(slot), None);
    assert_eq!(mine.memos(slot).iter().count(), 1);
    assert_eq!(theirs.memos(slot).iter().count(), 0);

    let mut rng = SplitMix64::new(5);
    let mut dealt = Vec::new();
    for _ in 0..32 {
        let kept = mine.determinize(&t, &mut rng);
        assert_eq!(kept.secret_choice(Seat::P0, slot), Some(goblin));
        let state = theirs.determinize(&t, &mut rng);
        state.check_invariants(&t).unwrap();
        let drawn = state.secret_choice(Seat::P0, slot).expect("a choice still");
        if !dealt.contains(&drawn) {
            dealt.push(drawn);
        }
    }
    assert_eq!(dealt.len(), TYPES.len());
    assert!(
        TYPES
            .iter()
            .all(|&subtype| dealt.contains(&value(&t, subtype)))
    );
}

/// Whether two permanents would be offered as one candidate must not tell another player that
/// their secret choices are the same, so they are always two.
#[test]
fn two_secret_choices_are_never_offered_as_one() {
    let (t, mut s) = game();
    let mut x = Scratch::new();
    let slots = [0, 1].map(|_| put(&t, &mut s, &mut x, Seat::P0, "Test Secret"));
    let both: Bitboard<_> = slots.into_iter().collect();
    for second in [Subtype::Goblin, Subtype::Human] {
        for (slot, subtype) in slots.into_iter().zip([Subtype::Goblin, second]) {
            // A later choice of the same permanent replaces the earlier one.
            s.choose_secretly(slot, value(&t, subtype), Seat::P0)
                .unwrap();
        }
        s.check_invariants(&t).unwrap();
        assert_eq!(vellum_kernel::decision::collapse(&s, both).count(), 2);
    }
}

/// "When this enchantment enters, secretly choose an opponent." and "Reveal the player you chose:
/// Draw a card."
static SECRET_OPPONENT: CardDef = CardDef {
    name: "Test Secret Opponent",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::spell().effect(&Effect::Choice(ChoiceEffect::RememberOpponentSecretly)),
            Ability::activated(Cost::of_parts(&[CostPart::REVEAL_CHOSEN_OPPONENT]))
                .effect(&vellum_card::prelude::draw(vellum_card::Players::You, 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "As this enchantment enters, secretly choose an opponent." and "Reveal the player you chose: Draw
/// a card."
static ENTERS_SECRETLY: CardDef = CardDef {
    name: "Test Secret Entry",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::replacing(&vellum_card::Replacement::CHOOSE_OPPONENT_SECRETLY),
            Ability::activated(Cost::of_parts(&[CostPart::REVEAL_CHOSEN_OPPONENT]))
                .effect(&vellum_card::prelude::draw(vellum_card::Players::You, 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Each player returns all enchantment cards from their graveyard to the battlefield."
static REUNION: CardDef = CardDef {
    name: "Test Reunion",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[
            Ability::spell().effect(&Effect::OwnersPut(&return_to_battlefield(cards_in(
                Zone::Graveyard,
                &each_player(),
                Filter::Types(Types::ENCHANTMENT),
            )))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static OPPONENT_CARDS: CardTable = CardTable::new(&[&SECRET_OPPONENT, &ENTERS_SECRETLY, &REUNION]);

/// With three players, neither opponent learns which of them was chosen: a state dealt for either
/// holds each of them at some time, and never the player who chose.
#[test]
fn only_the_player_who_chose_knows_a_secret_opponent() {
    let deck: &[(u8, &str)] = &[(8, "Test Secret Opponent")];
    let t = GameTable::for_seats(
        Format::CONSTRUCTED,
        &OPPONENT_CARDS,
        &[deck; 3],
        &[&[] as &[(u8, &str)]; 3],
    )
    .unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    crate::facade::rederive(&mut s, &t).unwrap();
    let slot = (crate::fixture_slots(s.zone(ZoneKey::Of(Seat::P0, Zone::Library))).next())
        .expect("a card");
    event::move_one(
        &mut s,
        &t,
        &mut Sink::off(),
        slot,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    crate::facade::rederive(&mut s, &t).unwrap();
    for chosen in [Seat::P1, Seat::P2] {
        // A later choice of the same permanent replaces the earlier one.
        s.choose_secretly(slot, ChosenValue::Player(chosen), Seat::P0)
            .unwrap();
        assert_eq!(s.chosen(slot), None, "no public choice");
        assert_eq!(s.secret_opponent(Seat::P0, slot), Some(chosen));
        assert_eq!(s.secret_opponent(chosen, slot), None);
        let mine = Observation::new(&s, Seat::P0);
        assert_eq!(mine.secret_choice(slot), Some(ChosenValue::Player(chosen)));
        assert_eq!(mine.memos(slot).iter().count(), 1);
        let mut rng = SplitMix64::new(5);
        for viewer in [Seat::P1, Seat::P2] {
            let theirs = Observation::new(&s, viewer);
            assert_eq!(theirs.secret_choice(slot), None);
            assert_eq!(theirs.memos(slot).iter().count(), 0);
            let mut dealt = [0; 3];
            for _ in 0..32 {
                let state = theirs.determinize(&t, &mut rng);
                let drawn = state.secret_opponent(Seat::P0, slot).expect("a choice");
                dealt[usize::from(drawn.get())] += 1;
            }
            assert!(dealt[0] == 0 && dealt[1] > 0 && dealt[2] > 0, "{dealt:?}");
        }
    }
}

/// An opponent chosen as a permanent enters is kept as secretly as one that an ability chooses: no
/// event names the player, no other seat reads them, and two permanents that enter together each keep
/// a choice of their own. Once one of them has left, it remembers nothing.
#[test]
fn an_opponent_chosen_as_a_permanent_enters_is_secret() {
    let deck: &[(u8, &str)] = &[(8, "Test Secret Entry")];
    let t = GameTable::for_seats(
        Format::CONSTRUCTED,
        &OPPONENT_CARDS,
        &[deck; 3],
        &[&[] as &[(u8, &str)]; 3],
    )
    .unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    crate::facade::rederive(&mut s, &t).unwrap();
    let both: Vec<_> = (crate::fixture_slots(s.zone(ZoneKey::Of(Seat::P0, Zone::Library))))
        .take(2)
        .collect();
    let mut sink = Sink::recording();
    event::move_batch(
        &mut s,
        &t,
        &mut sink,
        both.iter().copied().collect(),
        Zone::Battlefield,
        Reason::Effect,
        event::Entry::default(),
    )
    .unwrap();
    crate::facade::rederive(&mut s, &t).unwrap();
    assert!(
        !(sink.events().iter()).any(|e| matches!(e, event::Event::ValueChosen { .. })),
        "the log names a player"
    );
    for &slot in &both {
        assert_eq!(s.chosen(slot), None, "no public choice");
        assert_eq!(s.who_chose_secretly(slot), Some(Seat::P0));
        // A run that can't pause for the question takes its first answer.
        assert_eq!(s.secret_opponent(Seat::P0, slot), Some(Seat::P1));
        for viewer in [Seat::P1, Seat::P2] {
            let theirs = Observation::new(&s, viewer);
            assert_eq!(theirs.secret_choice(slot), None);
            assert_eq!(theirs.memos(slot).iter().count(), 0);
        }
    }
    let gone = both[0];
    event::move_one(&mut s, &t, &mut sink, gone, Zone::Exile, Reason::Effect).unwrap();
    assert_eq!(s.who_chose_secretly(gone), None);
    assert_eq!(s.who_chose_secretly(both[1]), Some(Seat::P0));
}

fn decide(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>) -> Decision<Large> {
    match next(s, t, x, &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

fn index_of(d: &Decision<Large>, wanted: impl Fn(Opt<Large>) -> bool) -> Choice {
    (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| d.candidates.option(c).is_some_and(&wanted))
        .expect("offered")
}

/// Two permanents that choose as they enter return under two players. While the second player is
/// asked, a state dealt for them holds each opponent the first player may have chosen, and a state
/// dealt for the first player keeps the choice they made.
#[test]
fn a_paused_entry_hides_the_earlier_players_secret_opponent() {
    let deck: &[(u8, &str)] = &[(4, "Test Secret Entry"), (4, "Test Reunion")];
    let t = GameTable::for_seats(
        Format::CONSTRUCTED,
        &OPPONENT_CARDS,
        &[deck; 3],
        &[&[] as &[(u8, &str)]; 3],
    )
    .unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    crate::facade::rederive(&mut s, &t).unwrap();
    let mut x = Scratch::<Large>::new();
    let to = |s: &mut State<Large>, player, name, zone| {
        let slot = (crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Library))))
            .find(|&slot| s.definition_name(&t, slot) == name)
            .expect("a card");
        s.move_object(&mut Sink::off(), slot, zone, Place::Top)
            .unwrap();
        slot
    };
    let first = to(&mut s, Seat::P0, "Test Secret Entry", Zone::Graveyard);
    to(&mut s, Seat::P1, "Test Secret Entry", Zone::Graveyard);
    let reunion = to(&mut s, Seat::P0, "Test Reunion", Zone::Hand);
    crate::facade::rederive(&mut s, &t).unwrap();

    let d = decide(&t, &mut s, &mut x);
    let choice = index_of(
        &d,
        |o| matches!(o, Opt::Cast { slot, .. } if slot == reunion),
    );
    apply(&mut s, &t, &mut x, &mut Replay, choice);
    let mut d = decide(&t, &mut s, &mut x);
    while d.kind == DecisionKind::Priority {
        let pass = index_of(&d, |o| o == Opt::Pass);
        apply(&mut s, &t, &mut x, &mut Replay, pass);
        d = decide(&t, &mut s, &mut x);
    }
    assert_eq!(
        (d.prompt.purpose, d.player),
        (Purpose::ChoosePlayer, Seat::P0)
    );
    let chosen = index_of(&d, |o| o == Opt::Player(Seat::P2));
    apply(&mut s, &t, &mut x, &mut Replay, chosen);
    let d = decide(&t, &mut s, &mut x);
    assert_eq!(
        (d.prompt.purpose, d.player),
        (Purpose::ChoosePlayer, Seat::P1)
    );
    let answer = index_of(&d, |o| o == Opt::Player(Seat::P0));

    let mut rng = SplitMix64::new(5);
    for (viewer, expected) in [
        (Seat::P1, [false, true, true]),
        (Seat::P0, [false, false, true]),
    ] {
        let observation = Observation::new(&s, viewer);
        let mut dealt = [false; 3];
        for _ in 0..32 {
            let mut state = observation.determinize(&t, &mut rng);
            apply(&mut state, &t, &mut x, &mut Replay, answer);
            let chosen = state.secret_opponent(Seat::P0, first).expect("a choice");
            dealt[usize::from(chosen.get())] = true;
        }
        assert_eq!(dealt, expected, "dealt for {viewer:?}");
    }
}
