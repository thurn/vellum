//! "+1/+0 for each opponent you have", with a test-only card: a player who has left the game is
//! no longer anyone's opponent (see CR 800.4a).

use vellum_card::{Amount, LayerSpec, Modification, Objects, Players};

use crate::COMMANDER_FORMAT;
use crate::LAND;
use crate::facade::card::{Ability, CardDef, Face, Supertypes, Types};
use crate::facade::ids::Seat;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Decklist, GameTable, Large, Profile, Replay, Scratch, State, Step, concede, next,
};

/// "This creature gets +1/+0 for each opponent you have."
static CAPTAIN: CardDef = vellum_card::card(
    "Test Captain",
    &[Face {
        supertypes: Supertypes::LEGENDARY,
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::PlayerCount(Players::EachOpponent),
                &Amount::Fixed(0),
            )],
        })],
        ..Face::EMPTY
    }],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &CAPTAIN]);

const LIBRARY: &Decklist = &[(99, "Test Land")];
const LEADER: &Decklist = &[(1, "Test Captain")];

/// The power follows the number of opponents still in the game.
#[test]
fn a_player_who_leaves_is_no_longer_counted() {
    let t = GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &[LIBRARY; 4], &[LEADER; 4], &[])
        .unwrap();
    let mut s = State::<Large>::deal(&t, 7, Profile::EXACT).unwrap();
    let captain = (s.commanders_of(Seat::P0).sole()).expect("one commander");
    s.board().place(captain, Zone::Battlefield).unwrap();
    crate::facade::rederive(&mut s, &t).unwrap();
    assert_eq!(s.power(&t, captain), 5);

    concede(&mut s, &t, &mut Scratch::new(), Seat::P2);
    let Step::Decide(_) = next(&mut s, &t, &mut Scratch::new(), &mut Replay) else {
        panic!("the game ended");
    };
    assert_eq!(s.power(&t, captain), 4);
    s.check_invariants(&t).unwrap();
}
