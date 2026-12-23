//! Win goals and the quantities effects read and change, from effects built with the
//! vocabulary's builders.

use crate::prelude::*;
use crate::{Colors, Quantities};

/// "Your devotion to blue is greater than or equal to the number of cards in your library".
const DEVOTION_COVERS_LIBRARY: Condition = Condition::Compare(
    Amount::Devotion {
        players: Players::You,
        colors: Colors::BLUE,
    },
    Comparison::AtLeast,
    Amount::Count(&library_of(&you())),
);

/// "Look at the top X cards of your library, where X is your devotion to blue. Put up to one
/// of them on top of your library and the rest on the bottom in a random order. If X is
/// greater than or equal to the number of cards in your library, you win the game": a dig,
/// then a win on a comparison of devotion with the library's size.
static DEVOTION_WIN: Effect = sequence(&[
    Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(3),
        take: Taken::None,
        top: 1,
        top_optional: true,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    },
    if_then(DEVOTION_COVERS_LIBRARY, &win_game(you())),
]);

#[test]
fn a_win_guarded_by_devotion_against_the_library_reads_both() {
    assert!(DEVOTION_WIN.wins_game());
    assert_eq!(
        DEVOTION_WIN.win_reads(),
        Quantities::OWN_LIBRARY | Quantities::OWN_PERMANENTS
    );
}

#[test]
fn a_draw_changes_the_library_and_the_hand() {
    let draw = draw(you(), 1);
    assert!(!draw.wins_game());
    assert_eq!(draw.win_reads(), Quantities::NONE);
    assert_eq!(
        draw.changes(),
        Quantities::OWN_LIBRARY | Quantities::OWN_HAND
    );
}

#[test]
fn an_opponent_losing_wins_and_an_unconditional_win_reads_nothing() {
    assert!(lose_game(Players::EachOpponent).wins_game());
    assert!(win_game(you()).wins_game());
    assert!(!lose_game(you()).wins_game());
    assert!(!win_game(Players::EachOpponent).wins_game());
    assert_eq!(win_game(you()).win_reads(), Quantities::NONE);
}

/// "Draw two cards. Then if your library has no cards in it, you win the game."
static DRAW_OUT: Effect = sequence(&[
    draw(you(), 2),
    if_then(
        Condition::Compare(
            Amount::Count(&library_of(&you())),
            Comparison::AtMost,
            Amount::Fixed(0),
        ),
        &win_game(you()),
    ),
]);

#[test]
fn drawing_out_wins_and_reads_the_library() {
    assert!(DRAW_OUT.wins_by_drawing_out());
    assert!(DRAW_OUT.wins_game());
    assert_eq!(DRAW_OUT.win_reads(), Quantities::OWN_LIBRARY);
}

/// "If an opponent has 3 or less life, that player loses the game": an opponent's life read.
static LOW_LIFE_LOSES: Effect = if_then(
    Condition::Compare(
        Amount::Life(Players::EachOpponent),
        Comparison::AtMost,
        Amount::Fixed(3),
    ),
    &lose_game(Players::EachOpponent),
);

#[test]
fn a_loss_guarded_by_life_reads_the_opponents_life() {
    assert!(LOW_LIFE_LOSES.wins_game());
    assert_eq!(LOW_LIFE_LOSES.win_reads(), Quantities::OPPONENT_LIFE);
}

/// "If you have ten or more cards in hand, you win the game; otherwise draw a card": the
/// condition of a branch that does not win is not read.
static HAND_WIN_OR_DRAW: Effect = sequence(&[
    if_then(
        Condition::Compare(
            Amount::Count(&hand_of(&you())),
            Comparison::AtLeast,
            Amount::Fixed(10),
        ),
        &win_game(you()),
    ),
    if_then(
        Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &draw(you(), 1),
    ),
]);

#[test]
fn only_conditions_guarding_a_win_are_read() {
    assert_eq!(HAND_WIN_OR_DRAW.win_reads(), Quantities::OWN_HAND);
}

/// "Put target creature card onto the battlefield under your control."
static REANIMATE: PutOnto = onto_battlefield_under(target(), you());

#[test]
fn each_kind_of_instruction_changes_its_quantity() {
    let cases = [
        (
            add_mana(you(), ManaSet::of(ManaColor::Colorless, 2)),
            Quantities::MANA,
        ),
        (
            deal_damage_to(Players::EachOpponent, 2),
            Quantities::OPPONENT_LIFE,
        ),
        (
            lose_life(Players::EachOpponent, 2),
            Quantities::OPPONENT_LIFE,
        ),
        (lose_life(you(), 2), Quantities::NONE),
        (mill(Players::EachOpponent, 3), Quantities::OPPONENT_LIBRARY),
        (mill(you(), 3), Quantities::OWN_LIBRARY),
        (
            add_player_counters(Players::EachOpponent, CounterKind::Poison, 2),
            Quantities::OPPONENT_POISON,
        ),
        (put_onto_battlefield(&REANIMATE), Quantities::OWN_PERMANENTS),
    ];
    for (effect, changed) in cases {
        assert_eq!(effect.changes(), changed, "{effect:?}");
    }
}

#[test]
fn quantities_combine_as_sets() {
    let both = Quantities::OWN_LIBRARY | Quantities::MANA;
    assert!(both.contains(Quantities::MANA));
    assert!(!both.contains(Quantities::OWN_HAND));
    assert_eq!(both.len(), 2);
    assert_eq!(
        both.intersection(Quantities::MANA | Quantities::OWN_HAND),
        Quantities::MANA
    );
    assert!(Quantities::NONE.is_empty());
}

#[test]
fn exiling_cards_from_your_library_changes_it() {
    static REST: Objects = Objects::CardsIn {
        players: &Players::You,
        zones: &[Zone::Library, Zone::Graveyard],
    };
    assert_eq!(
        exile(except_those(&REST)).changes(),
        Quantities::OWN_LIBRARY
    );
}

static REST: Objects = Objects::CardsIn {
    players: &Players::You,
    zones: &[Zone::Library, Zone::Graveyard],
};
static YOUR_LIBRARY: Objects = library_of(&Players::You);
static THEIR_LIBRARY: Objects = library_of(&Players::EachOpponent);
static YOUR_HAND: Objects = hand_of(&Players::You);

/// Doomsday: choose five, put them on top, exile the rest.
static DOOMSDAY: Effect = sequence(&[
    choose_cards(you(), REST, 5),
    put_into_library(those(), LibraryPosition::TopAnyOrder),
    exile(except_those(&REST)),
]);

/// Brainstorm: draw three, put two back.
static BRAINSTORM: Effect = sequence(&[
    draw(you(), 3),
    put_into_library(those(), LibraryPosition::Top),
]);

#[test]
fn a_spell_that_exiles_the_rest_of_your_library_is_a_pile_spell() {
    assert!(DOOMSDAY.empties_own_library());
    assert!(exile(YOUR_LIBRARY).empties_own_library());
    assert!(put_into_graveyard(YOUR_LIBRARY).empties_own_library());
}

#[test]
fn spells_that_only_use_part_of_a_library_are_not_pile_spells() {
    let not_pile = [
        BRAINSTORM,
        // Ponder, Thoughtseize, Personal Tutor and Dark Ritual.
        draw(you(), 1),
        exile(YOUR_HAND),
        mill(you(), 3),
        add_mana(you(), ManaSet::of(ManaColor::Black, 3)),
        // An opponent's whole library is not the caster's.
        exile(THEIR_LIBRARY),
        exile(except_those(&THEIR_LIBRARY)),
        put_into_library(YOUR_LIBRARY, LibraryPosition::Top),
    ];
    for effect in not_pile {
        assert!(!effect.empties_own_library(), "{effect:?}");
    }
}
