//! Cards put into a graveyard at the same time, which their owner may arrange
//! ([CR 404.3]). A card that counts the cards above it is put below the others.
//!
//! [CR 404.3]: https://yawgatog.com/resources/magic-rules/#R4043

use vellum_card::Regeneration;
use vellum_card::effect::build::return_to_battlefield;
use vellum_card::prelude::*;

use super::cast::BEAR;
use super::events::{advance_to, find, put, with_game};
use super::{LAND, begin};
use crate::Other as _;
use crate::facade::actions::destroy::destroy_all;
use crate::facade::replacement::event::Sink;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, GameTable, Profile, Scratch, State};
use vellum_kernel::format::Format;

/// "At the beginning of your upkeep, if this card is in your graveyard with three or more
/// creature cards above it, return it to the battlefield."
static CLIMBER: CardDef = card(
    "Test Climber",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .in_graveyard()
                .only_if(&Condition::CardsAboveInGraveyard(
                    Objects::This,
                    &Filter::Types(Types::CREATURE),
                    3,
                ))
                .effect(&return_to_battlefield(Objects::This)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &CLIMBER]);

const DECK: &Decklist = &[(3, "Test Bear"), (1, "Test Climber"), (36, "Test Land")];

#[test]
fn a_board_wipe_leaves_a_card_that_counts_the_cards_above_it_at_the_bottom() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let me = s.turn().starting_player();
    let them = me.other();
    let mut x = Scratch::new();
    // A land in hand makes each of its owner's main phases a decision to stop at.
    for player in [me, them] {
        let land = find(&s, &t, player, "Test Land");
        s.move_object(&mut Sink::off(), land, Zone::Hand, Place::Top)
            .unwrap();
    }
    let bears = [(); 3].map(|()| put(&t, &mut s, &mut x, me, "Test Bear"));
    // It entered last, so in game order it would be on top of the graveyard.
    let climber = put(&t, &mut s, &mut x, me, "Test Climber");
    with_game(&t, &mut s, &mut x, bears[0], |game, _| {
        let all = game.state().in_zone(Zone::Battlefield);
        let all = game.state().permanents_in(all);
        destroy_all(game, all, Regeneration::Allowed).unwrap();
    });
    assert_eq!(s.graveyard(me).len(), 4);
    assert_eq!(s.graveyard(me).first(), Some(&climber));

    // Past the upkeep of its owner's next turn, where the ability triggers and resolves.
    advance_to(&t, &mut s, &mut x, them, TurnStep::PrecombatMain);
    advance_to(&t, &mut s, &mut x, me, TurnStep::PrecombatMain);
    assert_eq!(s.object(climber).zone(), Zone::Battlefield);
}
