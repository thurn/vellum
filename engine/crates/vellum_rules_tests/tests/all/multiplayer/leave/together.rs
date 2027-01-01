//! Players who lose at one time, whose losses are all matched before the first of them leaves
//! (CR 704.3).

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{Players, Trigger};

use super::{BEAR, TREASON, pod_of};
use crate::LAND;
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::ids::Seat;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Replay, apply};

/// "Whenever a player loses the game, you gain 3 life."
static MOURNER: CardDef = CardDef {
    name: "Test Mourner",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(1),
        abilities: &[
            Ability::triggered(&Trigger::player_loses(Players::EachPlayer))
                .effect(&gain_life(you(), 3)),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &MOURNER]);

const DECK: &Decklist = &[(20, "Test Land"), (8, "Test Bear"), (1, "Test Mourner")];

#[test]
fn a_permanent_of_the_first_loser_to_leave_sees_the_others_lose() {
    let mut g = pod_of(4, &CARDS, DECK);
    // P0 owns the permanent and leaves first, being the active player. P1 controls it.
    let mourner = g.put(Seat::P0, "Test Mourner");
    let source = g.put(Seat::P1, "Test Bear");
    g.resolve_as(source, Seat::P1, &TREASON, Some(mourner));
    let before = g.life(Seat::P1);

    g.s.board().set_life(Seat::P0, 0);
    g.s.board().set_life(Seat::P2, 0);
    // P1 orders the two triggers, then they resolve.
    let order = g.decide();
    assert_eq!(order.kind, DecisionKind::TriggerOrder, "{order:?}");
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    g.pass_until(|s| s.stack().is_empty());

    assert_eq!(g.zone(mourner), Zone::Nowhere);
    // One trigger for each of the two losses.
    assert_eq!(g.life(Seat::P1), before + 6);
}
