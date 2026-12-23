//! What happened earlier in the turn, and amounts over other permanents, with test-only cards:
//! the cards a player discarded, the creatures that entered under their control, the kinds of
//! spell they cast, "another" permanent of a kind, and the greatest mana value among permanents.

use vellum_card::effect::build::{gain_life, if_then, you};
use vellum_card::phrases::power_is;
use vellum_card::prelude::{
    Ability, Amount, CardDef, Comparison, Condition, Face, Filter, LayerSpec, Modification,
    Objects, Players, Span, Stat, Subtype, Subtypes, Types, Zone as CardZone, card, mana,
    mana_value_at_least, mana_value_is,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Entry, Reason};
use crate::facade::state::{Count, Zone};
use crate::facade::{CardTable, Decklist, Profile};

const VILLAINS: Objects = Objects::All {
    zone: CardZone::Battlefield,
    filter: Filter::All(&[
        Filter::Subtype(Subtype::Villain),
        Filter::Whose(&Players::You),
    ]),
};

/// "Gets +2/+0 as long as you control another Villain."
static SCHEMER: CardDef = card(
    "Test Schemer",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Villain]))
        .power_toughness(1, 1)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::Other(&VILLAINS)),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 0)],
        })])],
);
/// "Power is equal to the greatest mana value among permanents you control", for {1}.
static HUNTER: CardDef = card(
    "Test Hunter",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(0, 4)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Greatest(
                Stat::ManaValue,
                &Objects::All {
                    zone: CardZone::Battlefield,
                    filter: Filter::Whose(&Players::You),
                },
            ))],
        })])],
);
static FIVE: CardDef = card(
    "Test Five",
    &[Face::EMPTY.cost(mana("{5}")).types(Types::ARTIFACT)],
);
/// "If you've cast a spell with mana value 0 this turn, you gain 1 life."
static ZERO: CardDef = card(
    "Test Zero",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&if_then(
            Condition::CastSpellThisTurn(Players::You, &mana_value_is(0)),
            &gain_life(you(), 1),
        ))])],
);
/// "If an opponent has cast a spell with mana value 0 this turn, you gain 10 life."
static OTHERS: CardDef = card(
    "Test Others",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&if_then(
            Condition::CastSpellThisTurn(Players::EachOpponent, &mana_value_is(0)),
            &gain_life(you(), 10),
        ))])],
);
/// Asks about nine kinds of spell, one more than a count of the small layout has bits.
static CURIOUS: CardDef = card(
    "Test Curious",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&if_then(
            Condition::Any(&[
                Condition::CastSpellThisTurn(Players::You, &mana_value_at_least(1)),
                Condition::CastSpellThisTurn(Players::You, &mana_value_at_least(2)),
                Condition::CastSpellThisTurn(Players::You, &mana_value_at_least(3)),
                Condition::CastSpellThisTurn(Players::You, &mana_value_at_least(4)),
                Condition::CastSpellThisTurn(Players::You, &mana_value_at_least(5)),
                Condition::CastSpellThisTurn(Players::You, &mana_value_at_least(6)),
                Condition::CastSpellThisTurn(Players::You, &mana_value_at_least(7)),
                Condition::CastSpellThisTurn(Players::You, &mana_value_at_least(8)),
                Condition::CastSpellThisTurn(Players::You, &Filter::Any),
            ]),
            &gain_life(you(), 1),
        ))])],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &SCHEMER, &HUNTER, &FIVE, &ZERO, &OTHERS, &CURIOUS]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (8, "Test Schemer"),
    (4, "Test Hunter"),
    (4, "Test Five"),
    (4, "Test Zero"),
    (4, "Test Others"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn power(g: &mut Game, slot: Slot) -> i32 {
    g.current();
    i32::from(g.s.power(&g.t, slot))
}

fn tally(g: &Game, count: Count, player: Seat) -> u8 {
    g.s.counted(&g.t, count, Span::ThisTurn, player)
}

fn moves(g: &mut Game, slots: &[Slot], to: Zone, reason: Reason) {
    let batch = slots.iter().copied().collect::<Bitboard>();
    event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        batch,
        to,
        reason,
        Entry::default(),
    )
    .unwrap();
}

/// Neither of two Villains counts itself, and each counts the other.
#[test]
fn another_villain_is_never_the_permanent_itself() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = g.give(me, "Test Schemer", Zone::Battlefield);
    g.give(them, "Test Schemer", Zone::Battlefield);
    assert_eq!(power(&mut g, first), 1);
    let second = g.give(me, "Test Schemer", Zone::Battlefield);
    assert_eq!((power(&mut g, first), power(&mut g, second)), (3, 3));
    moves(&mut g, &[second], Zone::Graveyard, Reason::Destroy);
    assert_eq!(power(&mut g, first), 1);
}

/// The power follows the permanents as they come and go, and in a hand it reads the owner's.
#[test]
fn a_power_is_the_greatest_mana_value_among_your_permanents() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let in_hand = g.give(me, "Test Hunter", Zone::Hand);
    assert_eq!(power(&mut g, in_hand), 0);
    let hunter = g.give(me, "Test Hunter", Zone::Battlefield);
    g.give(them, "Test Five", Zone::Battlefield);
    assert_eq!((power(&mut g, hunter), power(&mut g, in_hand)), (1, 1));
    let five = g.give(me, "Test Five", Zone::Battlefield);
    assert_eq!((power(&mut g, hunter), power(&mut g, in_hand)), (5, 5));
    moves(&mut g, &[five], Zone::Graveyard, Reason::Destroy);
    assert_eq!(power(&mut g, hunter), 1);
}

/// A card discarded counts for its owner wherever it goes, and one put into a graveyard from a
/// hand for another reason does not.
#[test]
fn a_discard_counts_wherever_the_card_goes() {
    let mut g = game();
    g.t.read_tallies(&[(Count::CardsDiscarded, Span::ThisTurn)]);
    let (me, them) = (g.me, g.them);
    let mut give = || g.give(me, "Test Land", Zone::Hand);
    let cards = [give(), give(), give(), give(), give()];
    moves(&mut g, &cards[..2], Zone::Graveyard, Reason::Discard);
    moves(&mut g, &cards[2..3], Zone::Exile, Reason::Discard);
    moves(&mut g, &cards[3..4], Zone::Graveyard, Reason::RandomDiscard);
    moves(&mut g, &cards[4..], Zone::Graveyard, Reason::Effect);
    assert_eq!(tally(&g, Count::CardsDiscarded, me), 4);
    assert_eq!(tally(&g, Count::CardsDiscarded, them), 0);
    g.s.begin_turn(&g.t).unwrap();
    assert_eq!(tally(&g, Count::CardsDiscarded, me), 0);
}

/// A card that leaves a graveyard counts for its owner wherever it goes, and one that leaves
/// another zone does not.
#[test]
fn a_card_that_left_a_graveyard_counts_for_its_owner() {
    let mut g = game();
    g.t.read_tallies(&[(Count::CardsLeftGraveyard, Span::ThisTurn)]);
    let (me, them) = (g.me, g.them);
    let mut give = |zone| g.give(me, "Test Land", zone);
    let cards = [
        give(Zone::Graveyard),
        give(Zone::Graveyard),
        give(Zone::Graveyard),
        give(Zone::Hand),
    ];
    moves(&mut g, &cards[..2], Zone::Exile, Reason::Exile);
    moves(&mut g, &cards[2..3], Zone::Hand, Reason::Effect);
    moves(&mut g, &cards[3..], Zone::Graveyard, Reason::Discard);
    assert_eq!(tally(&g, Count::CardsLeftGraveyard, me), 3);
    assert_eq!(tally(&g, Count::CardsLeftGraveyard, them), 0);
    g.s.begin_turn(&g.t).unwrap();
    assert_eq!(tally(&g, Count::CardsLeftGraveyard, me), 0);
}

/// Creatures count for the player they enter under, still there or not, and an artifact and a
/// land do not. Lands are counted apart.
#[test]
fn creatures_that_entered_are_counted_apart_from_lands() {
    let mut g = game();
    g.t.read_tallies(&[
        (Count::CreaturesEntered, Span::ThisTurn),
        (Count::LandsEntered, Span::ThisTurn),
    ]);
    let (me, them) = (g.me, g.them);
    let mut give = |name| g.give(me, name, Zone::Hand);
    let cards = [
        give("Test Hunter"),
        give("Test Schemer"),
        give("Test Five"),
        give("Test Land"),
    ];
    moves(&mut g, &cards, Zone::Battlefield, Reason::Effect);
    moves(&mut g, &cards[..1], Zone::Graveyard, Reason::Destroy);
    assert_eq!(tally(&g, Count::CreaturesEntered, me), 2);
    assert_eq!(tally(&g, Count::LandsEntered, me), 1);
    assert_eq!(tally(&g, Count::CreaturesEntered, them), 0);
}

/// Each kind is noted for the player who cast the spell, and the turn clears it.
#[test]
fn a_kind_of_spell_cast_is_noted_for_its_caster_until_the_turn_ends() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let others = g.give(me, "Test Others", Zone::Hand);
    g.pick(cast(others));
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 20, "no opponent cast a spell");
    let zero = g.give(me, "Test Zero", Zone::Hand);
    g.pick(cast(zero));
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 21);
    assert!(g.s.cast_spell_kind(&g.t, &mana_value_is(0), me));
    assert!(!g.s.cast_spell_kind(&g.t, &mana_value_is(0), them));
    g.s.begin_turn(&g.t).unwrap();
    assert!(!g.s.cast_spell_kind(&g.t, &mana_value_is(0), me));
}

/// A small count has eight bits, so the ninth kind asks for the large layout.
#[test]
fn a_ninth_kind_of_spell_needs_the_large_layout() {
    let mut g = Game::with(
        &CARDS,
        &[(40, "Test Curious"), (20, "Test Land")],
        Profile::EXACT,
    );
    assert_eq!(g.t.tallies().cast_filters().len(), 9);
    let me = g.me;
    let spell = g.give(me, "Test Curious", Zone::Hand);
    assert!(g.s.note_spell_kinds(&g.t, me, spell).is_err());
}
