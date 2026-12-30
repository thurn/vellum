//! The spell most recently cast this turn, when the player who cast it has left the game.

use vellum_card::Colors;

use super::*;
use crate::shared_color_costs::LABYRINTH;

static MAZES: CardTable = CardTable::new(&[&LAND, &LABYRINTH]);

/// A player who leaves takes their cards along (CR 800.4a), but the spell they cast was still the
/// last one cast this turn, so its colors stay banned until another spell is cast.
#[test]
fn the_last_spell_of_a_player_who_has_left_is_still_the_last_one() {
    let deck: &Decklist = &[(39, "Test Land"), (1, LABYRINTH.name)];
    let mut g = pod_of(4, &MAZES, deck);
    let cast = |g: &mut Pod, player, colors| {
        let kept = g.s.note_last_spell_colors(&g.t, player, colors);
        kept.expect("a byte holds five colors");
    };
    cast(&mut g, Seat::P1, Colors::RED);
    g.concede(Seat::P1);
    assert_eq!(g.s.last_spell_colors(&g.t), Colors::RED);
    cast(&mut g, Seat::P2, Colors::GREEN);
    assert_eq!(g.s.last_spell_colors(&g.t), Colors::GREEN);
}
