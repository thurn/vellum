//! "Cards in graveyards can't be the targets of spells or abilities." ([CR 115.1]), with test-only
//! cards.
//!
//! [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151

use vellum_card::effect::build::{return_to_hand, target};
use vellum_card::prelude::{
    Ability, CardDef, Face, Filter, Governed, Players, RuleChange, TargetKind, TargetSpec, Types,
    When, card, mana,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

const fn ban(players: Players) -> RuleChange {
    RuleChange {
        players,
        what: Governed::TargetGraveyardCards,
        when: When::Never,
    }
}

/// "Cards in graveyards can't be the targets of spells or abilities."
static BAN: CardDef = card(
    "Test Grave Ward",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&ban(Players::EachPlayer))])],
);

/// "Cards in graveyards can't be the targets of spells or abilities your opponents control."
static ONE_SIDED: CardDef = card(
    "Test One-Sided Ward",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&ban(Players::EachOpponent))])],
);

/// {0} instant: "Return target creature card from a graveyard to its owner's hand."
static RETURN: CardDef = card(
    "Test Return",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&return_to_hand(target()))])],
);

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static CARDS: CardTable = CardTable::new(&[&BAN, &ONE_SIDED, &RETURN, &BEAR, &LAND]);

const DECK: &Decklist = &[
    (2, BAN.name),
    (2, ONE_SIDED.name),
    (4, RETURN.name),
    (4, BEAR.name),
    (20, LAND.name),
];

/// The ban covers every graveyard, stops its own controller too, and ends with the permanent.
#[test]
fn no_card_in_a_graveyard_can_be_targeted() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, RETURN.name, Zone::Hand);
    g.give(g.me, BEAR.name, Zone::Graveyard);
    g.give(g.them, BEAR.name, Zone::Graveyard);
    assert!(g.offers_cast(spell));
    let ban = g.give(g.me, BAN.name, Zone::Battlefield);
    assert!(!g.offers_cast(spell));
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        ban,
        Zone::Exile,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    assert!(g.offers_cast(spell));
}

/// A target chosen before the ban began is illegal as the spell resolves (see CR 608.2b).
#[test]
fn a_target_chosen_before_the_ban_is_illegal() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, RETURN.name, Zone::Hand);
    let bear = g.give(g.me, BEAR.name, Zone::Graveyard);
    g.give(g.them, BEAR.name, Zone::Graveyard);
    g.pick(cast(spell));
    g.pick_object(bear);
    g.give(g.them, BAN.name, Zone::Battlefield);
    g.pass_both();
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

/// The players of the rule are those whose spells it stops.
#[test]
fn a_ban_on_opponents_leaves_its_controllers_spells() {
    for (mine, offered) in [(true, true), (false, false)] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let spell = g.give(g.me, RETURN.name, Zone::Hand);
        g.give(g.me, BEAR.name, Zone::Graveyard);
        let holder = if mine { g.me } else { g.them };
        g.give(holder, ONE_SIDED.name, Zone::Battlefield);
        assert_eq!(g.offers_cast(spell), offered);
    }
}
