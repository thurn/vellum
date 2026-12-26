//! A mana ability of a card in a graveyard, "{1}, Exile this card from your graveyard: Add one mana
//! of any color.": the card turns another source's mana into the color a spell needs and is exiled,
//! adds mana at priority, stays when the battlefield pays, and is never taken for a cost that needs
//! it in the graveyard.

use vellum_card::effect::build::{gain_life, you};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, Cost, CostAction, CostPart, Face, ManaColor, ManaSet, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::reference::{check_references, reference_sequences};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Payment, PlayerSet, Profile};
use vellum_card::ObjectAbility;

/// "{1}, Exile this card from your graveyard: Add one mana of any color." on a {1} artifact.
static LANTERN: CardDef = vellum_card::definition::card(
    "Test Lantern",
    &[Face {
        cost: vellum_card::mana("{1}"),
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of(
                vellum_card::mana("{1}"),
                &[CostPart::This(CostAction::Exile)],
            ),
            ManaSet::any_color(1),
        )
        .in_graveyard()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static RED: CardDef = vellum_card::definition::card(
    "Test Red",
    &[Face {
        cost: vellum_card::mana("{R}"),
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static ONE: CardDef = vellum_card::definition::card(
    "Test One",
    &[Face {
        cost: vellum_card::mana("{1}"),
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// {R}, and "As an additional cost to cast this spell, exile a card from your graveyard."
static BURIER: CardDef = vellum_card::definition::card(
    "Test Burier",
    &[Face {
        cost: vellum_card::mana("{R}"),
        types: Types::INSTANT,
        additional_cost: &[CostPart::exile(1, Zone::Graveyard, Filter::Any)],
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &LANTERN, &RED, &ONE, &BURIER]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, LANTERN.name),
    (2, RED.name),
    (2, ONE.name),
    (2, BURIER.name),
];

fn game(payment: Payment) -> Game {
    Game::with(
        &CARDS,
        DECK,
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

/// Answers any decision the cast left open with its first candidate, as a rollout does.
fn settle(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

/// Checks the solver's answers against the brute force for this position.
fn check(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    check_references(&g.s, &g.t).unwrap();
}

#[test]
fn a_card_in_a_graveyard_turns_a_lands_mana_into_the_color_a_spell_needs() {
    for (payment, human) in [
        (Payment::Greedy, false),
        (Payment::KeepMostPayable, false),
        (Payment::KeepMostPayable, true),
    ] {
        let mut g = game(payment);
        g.s.set_profile(Profile {
            payment,
            taps_mana: PlayerSet::of(human.then_some(g.me)),
            ..Profile::EXACT
        });
        let lantern = g.give(g.me, LANTERN.name, Zone::Graveyard);
        let red = g.give(g.me, RED.name, Zone::Hand);
        check(&mut g);
        assert!(!g.offers_cast(red), "nothing pays the {{1}}");
        let land = g.give(g.me, LAND.name, Zone::Battlefield);
        check(&mut g);
        assert!(g.offers_cast(red), "{payment:?}");
        g.pick(cast(red));
        settle(&mut g);
        assert_eq!(zone(&g, red), Zone::Stack, "{payment:?}");
        assert_eq!(zone(&g, lantern), Zone::Exile, "{payment:?}");
        assert!(g.s.object(land).is_tapped(), "{payment:?}");
        assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6], "{payment:?}");
    }
}

/// Two of the cards make one colored mana each for one other mana each, so one land pays one symbol
/// however many cards there are.
#[test]
fn each_card_exchanges_one_mana_once() {
    let mut g = game(Payment::Greedy);
    g.give(g.me, LANTERN.name, Zone::Graveyard);
    g.give(g.me, LANTERN.name, Zone::Graveyard);
    let pays = |g: &mut Game, cost: &'static str| {
        check(g);
        reference_sequences(&g.s, &g.t, g.me, vellum_card::mana(cost))
    };
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert_eq!(pays(&mut g, "{R}"), Some(true));
    assert_eq!(pays(&mut g, "{R}{R}"), Some(false));
    assert_eq!(pays(&mut g, "{2}"), Some(false));
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert_eq!(pays(&mut g, "{U}{R}"), Some(true));
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert_eq!(pays(&mut g, "{U}{R}{G}"), Some(false));
}

#[test]
fn a_manual_payment_floats_a_lands_mana_for_the_card() {
    let mut g = game(Payment::Manual);
    let lantern = g.give(g.me, LANTERN.name, Zone::Graveyard);
    let lands = [(); 2].map(|()| g.give(g.me, LAND.name, Zone::Battlefield));
    let red = g.give(g.me, RED.name, Zone::Hand);
    g.pick(cast(red));
    // The two lands are alike, so the first is tapped without a question. Its mana then pays the
    // {1}.
    let activate = Opt::Activate {
        slot: lantern,
        ability: ObjectAbility::own(0),
    };
    assert_eq!(g.current().kind, DecisionKind::ManaPayment);
    assert!(lands.iter().any(|&slot| g.s.object(slot).is_tapped()));
    g.pick(activate);
    settle(&mut g);
    assert_eq!(zone(&g, red), Zone::Stack);
    assert_eq!(zone(&g, lantern), Zone::Exile);
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
    assert!(!lands.iter().all(|&slot| g.s.object(slot).is_tapped()));
}

#[test]
fn at_priority_the_player_pays_the_price_and_names_the_color() {
    let mut g = game(Payment::KeepMostPayable);
    g.s.set_profile(Profile {
        payment: Payment::KeepMostPayable,
        taps_mana: PlayerSet::only(g.me),
        ..Profile::EXACT
    });
    let lantern = g.give(g.me, LANTERN.name, Zone::Graveyard);
    let activate = Opt::Activate {
        slot: lantern,
        ability: ObjectAbility::own(0),
    };
    // Something else to do, so that the player has a priority decision.
    g.give(g.me, LAND.name, Zone::Hand);
    assert!(index_of(&g.current(), activate).is_none());
    let land = g.give(g.me, LAND.name, Zone::Battlefield);
    g.pick(activate);
    let asked = g.current();
    assert_ne!(asked.kind, DecisionKind::Priority);
    let blue = (0..asked.candidates.len())
        .map(Choice::at)
        .find(|&c| {
            matches!(asked.candidates.option(c), Some(Opt::Number(n)) if n == 1)
                || matches!(
                    asked.candidates.option(c),
                    Some(Opt::Mana {
                        color: ManaColor::Blue,
                        ..
                    })
                )
        })
        .expect("blue among the five colors");
    assert_eq!(asked.candidates.len(), 5);
    g.choose(blue);
    assert_eq!(zone(&g, lantern), Zone::Exile);
    assert!(g.s.object(land).is_tapped());
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Blue], 1);
    assert_eq!(g.current().player, g.me, "who activated it has priority");
}

#[test]
fn a_payment_the_battlefield_can_make_leaves_the_card_in_the_graveyard() {
    for payment in [Payment::Greedy, Payment::KeepMostPayable] {
        let mut g = game(payment);
        let lantern = g.give(g.me, LANTERN.name, Zone::Graveyard);
        g.give(g.me, LAND.name, Zone::Battlefield);
        let one = g.give(g.me, ONE.name, Zone::Hand);
        g.pick(cast(one));
        settle(&mut g);
        assert_eq!(zone(&g, one), Zone::Stack, "{payment:?}");
        assert_eq!(zone(&g, lantern), Zone::Graveyard, "{payment:?}");
    }
}

/// On the battlefield, in a hand and in an opponent's graveyard the card makes no mana.
#[test]
fn the_ability_works_only_from_its_owners_graveyard() {
    let mut g = game(Payment::Greedy);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, LANTERN.name, Zone::Battlefield);
    g.give(g.me, LANTERN.name, Zone::Hand);
    g.give(g.them, LANTERN.name, Zone::Graveyard);
    let red = g.give(g.me, RED.name, Zone::Hand);
    check(&mut g);
    assert!(!g.offers_cast(red));
}

/// The card that is exiled for mana is gone before the spell's additional cost exiles a card of the
/// graveyard, so the spell needs another there.
#[test]
fn the_card_pays_mana_or_the_cost_that_exiles_it_and_not_both() {
    let mut g = game(Payment::KeepMostPayable);
    let lantern = g.give(g.me, LANTERN.name, Zone::Graveyard);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let burier = g.give(g.me, BURIER.name, Zone::Hand);
    assert!(!g.offers_cast(burier));
    let other = g.give(g.me, ONE.name, Zone::Graveyard);
    assert!(g.offers_cast(burier));
    g.pick(cast(burier));
    settle(&mut g);
    assert_eq!(zone(&g, burier), Zone::Stack);
    assert_eq!(zone(&g, lantern), Zone::Exile);
    assert_eq!(zone(&g, other), Zone::Exile);
}

/// Only a game with such a card looks in graveyards for mana.
#[test]
fn only_a_game_with_the_card_has_graveyard_mana() {
    static WITHOUT: CardTable = CardTable::new(&[&LAND, &RED]);
    let g = Game::with(&WITHOUT, &[(38, LAND.name), (2, RED.name)], Profile::EXACT);
    assert!(!g.t.can(Capability::GraveyardMana));
    assert!(game(Payment::Greedy).t.can(Capability::GraveyardMana));
}
