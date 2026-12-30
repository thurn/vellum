//! "If you have no land cards in hand, you may reveal your hand rather than pay this spell's mana
//! cost" ([`CostPart::RevealHand`] of an alternative cost, see CR 118.9): when it is offered, and
//! what it shows.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::replacement::event::Event;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile, Scratch, Slot};

const NO_LANDS: Condition = Condition::Compare(
    Amount::Count(&cards_in(
        Zone::Hand,
        &Players::You,
        Filter::Types(Types::LAND),
    )),
    Comparison::Equal,
    Amount::Fixed(0),
);

/// A sorcery for {9}, which no test here has the mana for.
static GRANT: CardDef = card(
    "Test Grant",
    &[Face::EMPTY
        .cost(mana("{9}"))
        .types(Types::SORCERY)
        .casting(&[CastingOption::alternative_if(
            &NO_LANDS,
            ManaCost::NONE,
            &[CostPart::RevealHand],
        )])
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

static OTHER: CardDef = card(
    "Test Other",
    &[Face::EMPTY
        .cost(mana("{9}"))
        .types(Types::CREATURE)
        .power_toughness(1, 1)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &GRANT, &OTHER]);
const DECK: &Decklist = &[(30, LAND.name), (5, GRANT.name), (5, OTHER.name)];

fn free(slot: Slot) -> Opt {
    Opt::cast(slot, FaceIx::FRONT, Castings::only(0))
}

fn reveals(g: &mut Game) -> Vec<Slot> {
    (g.x.events.drain())
        .filter_map(|event| {
            if let Event::Reveal { slot, .. } = event {
                Some(slot)
            } else {
                None
            }
        })
        .collect()
}

/// The whole hand is shown, and the spell itself is no longer in it.
#[test]
fn the_rest_of_the_hand_is_revealed_and_no_mana_is_paid() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.x = Scratch::recording();
    let spell = g.give(g.me, GRANT.name, Zone::Hand);
    let other = g.give(g.me, OTHER.name, Zone::Hand);
    g.pick(free(spell));
    assert_eq!(reveals(&mut g), [other]);
    assert_eq!(g.s.object(other).zone(), Zone::Hand);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

/// A hand of no cards can be revealed.
#[test]
fn the_last_card_in_hand_can_be_cast_this_way() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, GRANT.name, Zone::Hand);
    g.pick(free(spell));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

#[test]
fn a_land_in_hand_takes_the_offer_away() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, GRANT.name, Zone::Hand);
    g.give(g.me, LAND.name, Zone::Hand);
    assert!(index_of(&g.current(), free(spell)).is_none());
}
