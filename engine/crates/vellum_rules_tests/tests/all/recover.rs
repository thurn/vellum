//! Recover ([`Ability::recover`]): which deaths trigger a card in a graveyard, what its owner is
//! asked, and where the card goes when they pay, decline or can't pay.
//!
//! Implements: none. Exercises recover (CR 702.59), what a graveyard's card sees of a death
//! (CR 603.10a) and a card that is a new object after it moves (CR 400.7).

use vellum_card::ObjectAbility;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Outcome, Profile, Replay, Step, next,
};

/// "Destroy target creature." and "Recover {1}"
static ROT: CardDef = card(
    "Test Recover Rot",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&destroy(target())),
            Ability::recover(Cost::mana(ManaCost::generic(1))),
        ])],
);

/// A 2/2 with "Recover—Pay half your life, rounded up."
static ASSASSIN: CardDef = card(
    "Test Recover Assassin",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::recover(Cost::part(&CostPart::LifeFor(
            &Amount::Half {
                of: &Amount::Life(Players::You),
                round_up: true,
            },
        )))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static BEAR: CardDef = card(
    "Test Recover Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1 creature token.
static SPIRIT: CardDef = card(
    "Spirit",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

const DESTROY_ONE: u8 = 0;
const DESTROY_ALL: u8 = 1;
const EXILE_CARD: u8 = 2;
const MAKE_TOKEN: u8 = 3;

/// "{0}: Destroy target creature.", "{0}: Destroy all creatures.", "{0}: Exile target card from a
/// graveyard." and "{0}: Create a 1/1 Spirit creature token."
static ALTAR: CardDef = CardDef {
    tokens: &[&SPIRIT],
    ..card(
        "Test Recover Altar",
        &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&destroy(target())),
            Ability::activated(Cost::NONE)
                .effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
                .effect(&exile(target())),
            Ability::activated(Cost::NONE).effect(&create_tokens(you(), &SPIRIT, 1)),
        ])],
    )
};

static CARDS: CardTable = CardTable::new(&[&LAND, &ROT, &ASSASSIN, &BEAR, &ALTAR]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, ROT.name),
    (2, ASSASSIN.name),
    (4, BEAR.name),
    (1, ALTAR.name),
];

struct Board {
    g: Game,
    altar: Slot,
}

impl Board {
    /// The starting player controls the altar and `lands` lands.
    fn new(lands: usize) -> Board {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let altar = g.give(g.me, ALTAR.name, Zone::Battlefield);
        for _ in 0..lands {
            g.give(g.me, LAND.name, Zone::Battlefield);
        }
        Board { g, altar }
    }

    /// Activates the altar's ability at `index`, at `target` if it takes one.
    fn activate(&mut self, index: u8, target: Option<Slot>) {
        self.g.pick(Opt::Activate {
            slot: self.altar,
            ability: ObjectAbility::own(index),
        });
        self.target(target);
    }

    /// Chooses `target`, unless it was the only one and so is chosen already.
    fn target(&mut self, target: Option<Slot>) {
        if let Some(target) = target
            && self.g.current().kind != DecisionKind::Priority
        {
            self.g.pick_object(target);
        }
    }

    /// [`Board::activate`], resolved, with the triggers that follow put on the stack.
    fn resolve(&mut self, index: u8, target: Option<Slot>) {
        self.activate(index, target);
        self.g.pass_both();
        self.g.current();
    }

    fn zone(&self, slot: Slot) -> Zone {
        self.g.s.object(slot).zone()
    }

    fn stack(&self) -> usize {
        self.g.s.stack().len()
    }

    fn life(&self) -> i16 {
        self.g.s.player(self.g.me).life()
    }

    /// Resolves the top of the stack and checks that it asks the starting player about `card`
    /// for `purpose`.
    fn asks(&mut self, card: Slot, purpose: Purpose) {
        self.g.pass_both();
        let d = self.g.current();
        assert_eq!(
            (d.kind, d.player),
            (DecisionKind::YesNo, self.g.me),
            "{d:?}"
        );
        assert_eq!(d.prompt.purpose, purpose);
        assert_eq!(d.about.sole(), Some(card), "the prompt shows the card");
    }

    /// Resolves the top of the stack and checks that it asks nothing.
    fn asks_nothing(&mut self) {
        self.g.pass_both();
        assert_eq!(self.g.current().kind, DecisionKind::Priority);
    }
}

#[test]
fn paying_the_mana_returns_the_card_and_declining_exiles_it() {
    for (answer, to, tapped) in [(Opt::Yes, Zone::Hand, true), (Opt::No, Zone::Exile, false)] {
        let mut b = Board::new(1);
        let me = b.g.me;
        let rot = b.g.give(me, ROT.name, Zone::Graveyard);
        let bear = b.g.give(me, BEAR.name, Zone::Battlefield);
        b.resolve(DESTROY_ONE, Some(bear));
        assert_eq!(b.stack(), 1);
        b.asks(rot, Purpose::MayPay);
        assert_eq!(b.g.current().prompt.cost, ManaCost::generic(1));
        b.g.pick(answer);
        assert_eq!(b.zone(rot), to);
        let land = |&slot: &Slot| b.g.s.definition_name(&b.g.t, slot) == LAND.name;
        let mut lands = b.g.s.battlefield().iter().copied().filter(land);
        assert_eq!(lands.any(|slot| b.g.s.object(slot).is_tapped()), tapped);
        assert_eq!(b.zone(bear), Zone::Graveyard);
    }
}

/// "A player can't pay a cost without having the necessary resources to pay it fully" (CR 118.3).
#[test]
fn a_cost_that_cant_be_paid_asks_nothing_and_exiles_the_card() {
    let mut b = Board::new(0);
    let me = b.g.me;
    let rot = b.g.give(me, ROT.name, Zone::Graveyard);
    let bear = b.g.give(me, BEAR.name, Zone::Battlefield);
    b.resolve(DESTROY_ONE, Some(bear));
    b.asks_nothing();
    assert_eq!(b.zone(rot), Zone::Exile);
}

#[test]
fn half_of_an_odd_life_total_is_rounded_up() {
    let mut b = Board::new(0);
    let me = b.g.me;
    b.g.s.board().set_life(me, 15);
    let assassin = b.g.give(me, ASSASSIN.name, Zone::Graveyard);
    let bear = b.g.give(me, BEAR.name, Zone::Battlefield);
    b.resolve(DESTROY_ONE, Some(bear));
    b.asks(assassin, Purpose::UnlessPaysLife);
    assert_eq!(b.g.current().prompt.count, 8);
    b.g.pick(Opt::Yes);
    assert_eq!((b.life(), b.zone(assassin)), (7, Zone::Hand));
}

/// Half of 1 life, rounded up, is 1, which the player may pay (CR 119.4) and then loses.
#[test]
fn a_player_at_one_life_may_pay_it_and_loses() {
    let mut b = Board::new(0);
    let (me, them) = (b.g.me, b.g.them);
    b.g.s.board().set_life(me, 1);
    let assassin = b.g.give(me, ASSASSIN.name, Zone::Graveyard);
    let bear = b.g.give(me, BEAR.name, Zone::Battlefield);
    b.resolve(DESTROY_ONE, Some(bear));
    b.asks(assassin, Purpose::UnlessPaysLife);
    assert_eq!(b.g.current().prompt.count, 1);
    b.g.pick(Opt::Yes);
    let g = &mut b.g;
    let step = next(&mut g.s, &g.t, &mut g.x, &mut Replay);
    assert!(matches!(step, Step::Over(Outcome::Win(winner)) if winner == them));
}

/// The card was not in the graveyard before the event that put it there, so it doesn't see the
/// creatures that died with it, nor its own death.
#[test]
fn a_card_that_dies_with_a_creature_does_not_trigger() {
    let mut b = Board::new(0);
    let me = b.g.me;
    let assassin = b.g.give(me, ASSASSIN.name, Zone::Battlefield);
    b.g.give(me, BEAR.name, Zone::Battlefield);
    b.resolve(DESTROY_ALL, None);
    assert_eq!(b.zone(assassin), Zone::Graveyard);
    assert_eq!(b.stack(), 0);
}

#[test]
fn of_three_triggers_only_the_first_to_resolve_asks() {
    for (answer, to) in [(Opt::Yes, Zone::Hand), (Opt::No, Zone::Exile)] {
        let mut b = Board::new(3);
        let me = b.g.me;
        let rot = b.g.give(me, ROT.name, Zone::Graveyard);
        for _ in 0..3 {
            b.g.give(me, BEAR.name, Zone::Battlefield);
        }
        b.resolve(DESTROY_ALL, None);
        while b.g.current().kind != DecisionKind::Priority {
            b.g.choose(Choice(0));
        }
        assert_eq!(b.stack(), 3);
        b.asks(rot, Purpose::MayPay);
        b.g.pick(answer);
        assert_eq!((b.zone(rot), b.stack()), (to, 2));
        b.asks_nothing();
        b.asks_nothing();
        assert_eq!((b.zone(rot), b.stack()), (to, 0));
    }
}

#[test]
fn a_token_you_own_triggers_it() {
    let mut b = Board::new(1);
    let me = b.g.me;
    let rot = b.g.give(me, ROT.name, Zone::Graveyard);
    b.resolve(MAKE_TOKEN, None);
    b.resolve(DESTROY_ALL, None);
    assert_eq!(b.stack(), 1);
    b.asks(rot, Purpose::MayPay);
}

/// A creature goes to its owner's graveyard whoever controlled it (CR 400.3).
#[test]
fn the_owner_of_the_creature_decides_whose_card_triggers() {
    let mut b = Board::new(1);
    let (me, them) = (b.g.me, b.g.them);
    let mine = b.g.give(me, ROT.name, Zone::Graveyard);
    let theirs = b.g.give(them, ROT.name, Zone::Graveyard);
    b.g.give(them, LAND.name, Zone::Battlefield);
    let bear = b.g.give(them, BEAR.name, Zone::Battlefield);
    b.g.s.board().set_controller(bear, me);
    crate::facade::rederive(&mut b.g.s, &b.g.t).unwrap();
    b.resolve(DESTROY_ONE, Some(bear));
    assert_eq!(b.stack(), 1);
    b.g.pass_both();
    let d = b.g.current();
    assert_eq!((d.kind, d.player), (DecisionKind::YesNo, them));
    assert_eq!(d.about.sole(), Some(theirs));
    b.g.pick(Opt::Yes);
    assert_eq!(b.zone(theirs), Zone::Hand);
    assert_eq!(b.zone(mine), Zone::Graveyard);
}

#[test]
fn a_card_that_left_the_graveyard_is_neither_asked_about_nor_exiled() {
    let mut b = Board::new(1);
    let me = b.g.me;
    let rot = b.g.give(me, ROT.name, Zone::Graveyard);
    let bear = b.g.give(me, BEAR.name, Zone::Battlefield);
    b.resolve(DESTROY_ONE, Some(bear));
    b.activate(EXILE_CARD, Some(rot));
    b.g.pass_both();
    assert_eq!((b.zone(rot), b.stack()), (Zone::Exile, 1));
    // Back in the graveyard it is another object, which the trigger doesn't find.
    b.g.s
        .move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            rot,
            Zone::Graveyard,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
    b.asks_nothing();
    assert_eq!((b.zone(rot), b.stack()), (Zone::Graveyard, 0));
}

/// The spell is still on the stack while the creature it destroys dies.
#[test]
fn a_spell_does_not_see_the_creature_it_destroys() {
    let mut b = Board::new(1);
    let me = b.g.me;
    let rot = b.g.give(me, ROT.name, Zone::Hand);
    let bear = b.g.give(me, BEAR.name, Zone::Battlefield);
    b.g.pick(cast(rot));
    b.target(Some(bear));
    b.g.pass_both();
    b.g.current();
    assert_eq!(
        (b.zone(bear), b.zone(rot)),
        (Zone::Graveyard, Zone::Graveyard)
    );
    assert_eq!(b.stack(), 0);
}

#[test]
fn two_cards_with_recover_each_ask_for_themselves() {
    let mut b = Board::new(2);
    let me = b.g.me;
    let cards = [ROT.name; 2].map(|name| b.g.give(me, name, Zone::Graveyard));
    let bear = b.g.give(me, BEAR.name, Zone::Battlefield);
    b.resolve(DESTROY_ONE, Some(bear));
    while b.g.current().kind != DecisionKind::Priority {
        b.g.choose(Choice(0));
    }
    assert_eq!(b.stack(), 2);
    for answer in [Opt::Yes, Opt::No] {
        b.g.pass_both();
        assert_eq!(b.g.current().prompt.purpose, Purpose::MayPay);
        b.g.pick(answer);
    }
    let zones = cards.map(|slot| b.zone(slot));
    assert!(
        zones.contains(&Zone::Hand) && zones.contains(&Zone::Exile),
        "{zones:?}"
    );
}
