//! Milling as a cost ([CR 701.17b]): "A player can't mill a number of cards greater than the
//! number of cards in their library. ... Similarly, the player can't pay a cost that includes
//! milling a number of cards greater than the number of cards in their library." It moves cards from the library to a public
//! zone, so it is paid after the other parts ([CR 601.2h]), and its ability is no mana ability
//! ([CR 605.1a]): it uses the stack.
//!
//! [CR 701.17b]: https://yawgatog.com/resources/magic-rules/#R70117b
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
//! [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a

use vellum_card::effect::build::{add_mana_of_kind, you};

use super::LAND;
use super::cast::Game;
use crate::facade::card::{
    Ability, Amount, CardDef, Cost, CostPart, Face, ManaColor, ManaCost, ObjectAbility, Types,
};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{Event, Sink};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile, Scratch};

/// "{T}, Mill a card: Add {C}.", as Millikin and Deranged Assistant.
static MILLER: CardDef = vellum_card::definition::card(
    "Test Miller",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(0),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::of(
            ManaCost::NONE,
            &[CostPart::TAP, CostPart::Mill(1)],
        ))
        .effect(&add_mana_of_kind(
            you(),
            ManaColor::Colorless,
            Amount::Fixed(1),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &MILLER]);
const DECK: &Decklist = &[(30, "Test Land"), (2, "Test Miller")];

/// A game whose starting player has a Test Miller on the battlefield and `cards` cards in their
/// library, and the option that activates its ability.
fn miller_with_library(cards: usize) -> (Game, Slot, Opt) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, MILLER.name, Zone::Battlefield);
    while g.s.library(g.me).len() > cards {
        let top = g.s.library(g.me)[0];
        g.s.move_object(&mut Sink::off(), top, Zone::Exile, Place::Top)
            .unwrap();
    }
    let activate = Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    };
    (g, slot, activate)
}

fn offered(g: &mut Game, opt: Opt) -> bool {
    let d = g.current();
    super::cast::index_of(&d, opt).is_some()
}

#[test]
fn an_empty_library_cannot_pay_a_mill() {
    let (mut g, _, activate) = miller_with_library(0);
    assert!(!offered(&mut g, activate));
}

/// With one card, the cost is paid: the card is in the graveyard while the ability waits on the
/// stack, and the ability adds its mana only as it resolves.
#[test]
fn a_mill_is_paid_before_the_ability_resolves_on_the_stack() {
    let (mut g, miller, activate) = miller_with_library(1);
    assert!(offered(&mut g, activate));
    g.pick(activate);
    assert!(g.s.library(g.me).is_empty());
    assert_eq!(g.s.zone(ZoneKey::Of(g.me, Zone::Graveyard)).count(), 1);
    assert!(g.s.object(miller).is_tapped());
    assert_eq!(g.s.stack().len(), 1, "the ability uses the stack");
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(
        g.s.player(g.me).mana().amounts()[ManaColor::Colorless.index()],
        1
    );
}

/// The tap is paid first and the mill last (see CR 601.2h).
#[test]
fn the_mill_is_paid_after_the_tap() {
    let (mut g, miller, activate) = miller_with_library(3);
    g.x = Scratch::recording();
    g.pick(activate);
    let events: Vec<_> = g.x.events.drain().collect();
    let tap = events
        .iter()
        .position(|e| matches!(e, Event::Tap { object, .. } if object.slot == miller))
        .expect("the miller was tapped");
    let mill = events
        .iter()
        .position(|e| {
            matches!(
                e,
                Event::ZoneChange {
                    from: Zone::Library,
                    to: Zone::Graveyard,
                    ..
                }
            )
        })
        .expect("a card was milled");
    assert!(tap < mill, "{events:?}");
}
