//! "{X}, {T}: You gain 1 life. X is the mana value of the exiled card": with no card exiled, X is
//! undefined, so the cost can't be paid ([`CostPart::GenericMana`] of [`Objects::ExiledWithThis`]).

use vellum_card::prelude::*;
use vellum_card::{AbilityIx, ObjectAbility};
use vellum_kernel::memos::{LinkKind, Memo};

use super::LAND;
use super::cast::{BEAR, Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone as In;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile};

static PORTAL: CardDef = card(
    "Test Portal",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::of_parts(&[
            CostPart::GenericMana(&Amount::ManaValue(Objects::ExiledWithThis)),
            CostPart::TAP,
        ]))
        .effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &PORTAL]);
const DECK: &Decklist = &[(30, "Test Land"), (4, "Test Bear"), (4, "Test Portal")];

/// A game with the artifact, and `exiled` exiled with it if it names a card.
fn game(exiled: Option<&str>) -> (Game, Slot, Option<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let portal = g.give(me, PORTAL.name, In::Battlefield);
    let card = exiled.map(|name| g.give(me, name, In::Exile));
    if let Some(card) = card {
        let link = Memo::linked(LinkKind::ExiledWith, g.s.object_ref(portal));
        g.s.remember(card, link).unwrap();
    }
    (g, portal, card)
}

const fn activation(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    }
}

fn offers(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    index_of(&d, activation(slot)).is_some()
}

#[test]
fn the_ability_cant_be_activated_with_no_card_exiled() {
    let (mut g, portal, _) = game(None);
    let me = g.me;
    assert!(!offers(&mut g, portal));
    for _ in 0..3 {
        g.give(me, LAND.name, In::Battlefield);
    }
    assert!(!offers(&mut g, portal), "no mana pays it");
}

/// A card whose mana value is 0 makes a cost of {0}, which no mana is needed for.
#[test]
fn an_exiled_card_with_mana_value_zero_makes_a_cost_of_nothing() {
    let (mut g, portal, _) = game(Some(LAND.name));
    let before = g.s.player(g.me).life();
    g.pick(activation(portal));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), before + 1);
}

/// {1}{W} costs {2}. Once the card has left exile, none is exiled with the artifact.
#[test]
fn the_cost_is_the_mana_value_until_the_card_leaves_exile() {
    let (mut g, portal, card) = game(Some(BEAR.name));
    let me = g.me;
    g.give(me, LAND.name, In::Battlefield);
    assert!(!offers(&mut g, portal));
    g.give(me, LAND.name, In::Battlefield);
    assert!(offers(&mut g, portal));
    g.s.move_object(&mut Sink::off(), card.unwrap(), In::Hand, Place::Top)
        .unwrap();
    assert!(!offers(&mut g, portal));
}
