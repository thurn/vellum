//! Mana for kicked spells and a multikicker cost ([CR 702.33d]): "If a spell's controller
//! declares the intention to pay any of that spell's kicker costs, that spell has been
//! 'kicked.'" A spell that such mana must pay for is offered where one payment of its
//! multikicker cost makes the whole cost payable, and then is kicked at least once.
//!
//! [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d

use vellum_card::{
    AlsoPays, Amount, CastingOption, Filter, ManaRestriction, PaidAmount, Replacement, ZoneSet,
    mana,
};

use super::cast::{Game, ISLAND, cast};
use crate::facade::card::{Ability, CardDef, Face, ManaColor, ManaSet, Purpose, Types};
use crate::facade::ids::Slot;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, Decklist, Opt, PlayerSet, Profile};

static KICKED_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::WasKicked,
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

/// "{T}: Add {U}. Spend this mana only to cast a kicked spell."
static KICKED_LAND: CardDef = vellum_card::card(
    "Test Kicked Land",
    &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&KICKED_SPELLS)
        ],
        ..Face::EMPTY
    }],
);

/// {2} 1/1 creature: Multikicker {1}. It enters with a +1/+1 counter on it for each time it was
/// kicked.
static KICKED_BEAR: CardDef = vellum_card::card(
    "Test Multikicker Bear",
    &[Face {
        cost: mana("{2}"),
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        casting: &[CastingOption::Multikicker(mana("{1}"))],
        abilities: &[Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::TimesKicked),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&ISLAND, &KICKED_LAND, &KICKED_BEAR]);

const DECK: &Decklist = &[
    (20, ISLAND.name),
    (10, KICKED_LAND.name),
    (10, KICKED_BEAR.name),
];

/// A game with this many Islands and lands whose mana pays only for kicked spells, and the card to
/// cast in hand.
fn game(islands: u8, kicked_lands: u8) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..islands {
        g.give(g.me, ISLAND.name, Zone::Battlefield);
    }
    for _ in 0..kicked_lands {
        g.give(g.me, KICKED_LAND.name, Zone::Battlefield);
    }
    let bear = g.give(g.me, KICKED_BEAR.name, Zone::Hand);
    (g, bear)
}

#[test]
fn a_multikicker_spell_is_offered_where_only_its_kicked_cost_is_payable() {
    for (islands, kicked_lands, offered) in [
        (1, 1, false), // {2} takes both, but only once kicked, which takes three.
        (1, 2, true),
        (0, 2, false),
        (0, 3, true),
        (2, 0, true),
    ] {
        let (mut g, bear) = game(islands, kicked_lands);
        assert_eq!(
            g.offers_cast(bear),
            offered,
            "{islands} Islands and {kicked_lands} lands for kicked spells"
        );
    }
}

#[test]
fn zero_payments_are_an_answer_only_where_they_can_be_paid_for() {
    for (islands, kicked_lands, numbers) in [
        (1, 3, vec![1, 2]),
        (2, 2, vec![0, 1, 2]),
        (4, 0, vec![0, 1, 2]),
    ] {
        let (mut g, bear) = game(islands, kicked_lands);
        g.pick(cast(bear));
        let d = g.decide();
        assert_eq!(d.prompt.purpose, Purpose::Multikicker);
        let expected: Vec<Opt> = numbers.into_iter().map(Opt::Number).collect();
        assert_eq!(d.candidates.options().collect::<Vec<_>>(), expected);
    }
}

#[test]
fn the_only_number_of_payments_is_asked_of_the_player_the_profile_names() {
    for named in [false, true] {
        let (mut g, bear) = game(1, 2);
        g.s.set_profile(Profile {
            asks_targets: PlayerSet::of(named.then_some(g.me)),
            ..Profile::EXACT
        });
        let d = g.decide();
        let c = super::cast::index_of(&d, cast(bear)).expect("the cast is offered");
        crate::facade::apply(&mut g.s, &g.t, &mut g.x, &mut crate::facade::Replay, c);
        let d = g.decide();
        assert_eq!(d.prompt.purpose == Purpose::Multikicker, named, "{d:?}");
        if named {
            assert_eq!(
                d.candidates.options().collect::<Vec<_>>(),
                vec![Opt::Number(1)]
            );
        } else {
            g.pass_both();
            assert_eq!(g.s.counters_of(bear, CounterKind::PlusOne), 1);
        }
    }
}
