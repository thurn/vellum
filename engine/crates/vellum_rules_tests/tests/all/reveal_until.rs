//! Revealing cards from the top of a library until a card of a kind is revealed, then acting
//! on every revealed card or on the one that matched.

use vellum_card::effect::build::reveal_until_then;
use vellum_card::effect::build::{
    exile, gain_life, last_of_those, matching, nonland, put_into_graveyard, put_into_library,
    return_to_hand, reveal_until, sequence, target_player, those, you,
};
use vellum_card::{
    Amount, Comparison, Condition, DamageMatch, Effect, LibraryOrder, LibraryPosition, LibraryRest,
    ManaCost, Objects, Players, PutTo, Recipients, Replaced, Replacement, Revealed, Rewrite,
    SpecIx,
};

use super::cast::{Game, cast};
use super::{LAND, SPELL_A};
use crate::facade::card::{Ability, CardDef, Face, TargetSpec, Types};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};
use vellum_card::Filter;

/// Balustrade Spy's shape: "target player reveals cards from the top of their library until
/// they reveal a land card, then puts those cards into their graveyard", and a life gained
/// after, which shows that the effect went on.
static SPY: CardDef = vellum_card::definition::card(
    "Test Reveal Spy",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal_until(target_player(), Filter::Types(Types::LAND)),
                put_into_graveyard(those()),
                gain_life(you(), 1),
            ]))])],
);

/// Treats the matching card apart from the rest: "reveal cards from the top of your library
/// until you reveal a land card. Exile that card."
static DRUID: CardDef = vellum_card::definition::card(
    "Test Reveal Druid",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[
            reveal_until(you(), Filter::Types(Types::LAND)),
            exile(last_of_those()),
        ]))])],
);

/// Explosive Revelation's reveal: the card found goes to hand and the rest to the bottom "in any
/// order", which its player is asked for.
static ORDERER: CardDef = vellum_card::definition::card(
    "Test Reveal Orderer",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&reveal_until_then(
            you(),
            Filter::Types(Types::PLANESWALKER),
            &Revealed {
                found: PutTo::Hand { reveal: false },
                rest: LibraryRest::Bottom(LibraryOrder::Any),
                matches: 1,
            },
        ))])],
);

/// Explosive Revelation's shape: deals damage equal to the nonland card's mana value before
/// putting it into hand and ordering the rest on the bottom of the library.
const REVEALED: Objects = Objects::RevealedBy(&Players::You);
static REVELATION: CardDef = vellum_card::definition::card(
    "Test Reveal Revelation",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                reveal_until(you(), nonland()),
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::ManaValue(Objects::LastOfThose),
                },
                return_to_hand(matching(&REVEALED, nonland())),
                put_into_library(REVEALED, LibraryPosition::BottomAnyOrder),
            ]))])],
);

/// Second land name so two revealed lands are distinct and their owner is asked to order them.
static LAND_B: CardDef =
    vellum_card::definition::card("Test Reveal Land B", &[Face::EMPTY.types(Types::LAND)]);

/// Three-mana nonland card for [`REVELATION`] to reveal.
static THREE_DROP: CardDef = vellum_card::definition::card(
    "Test Reveal Three Drop",
    &[Face::EMPTY.cost(ManaCost::generic(3)).types(Types::SORCERY)],
);

/// Prevents all damage while its controller has no cards in hand: tells whether damage was
/// dealt before the revealed nonland card moved into hand.
static EMPTY_HAND_SHIELD: CardDef = vellum_card::definition::card(
    "Test Reveal Empty Hand Shield",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: None,
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::InZoneOf {
                zone: vellum_card::Zone::Hand,
                players: &Players::You,
                filter: Filter::Any,
            }),
            Comparison::AtMost,
            Amount::Fixed(0),
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &LAND_B,
    &SPELL_A,
    &THREE_DROP,
    &SPY,
    &DRUID,
    &ORDERER,
    &REVELATION,
    &EMPTY_HAND_SHIELD,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (20, SPELL_A.name),
    (1, SPY.name),
    (1, DRUID.name),
];

/// Deck for [`REVELATION`] tests: two distinct lands, a three-mana spell, the spell itself,
/// and the empty-hand prevention shield.
const REVELATION_DECK: &Decklist = &[
    (10, LAND.name),
    (10, LAND_B.name),
    (10, SPELL_A.name),
    (4, THREE_DROP.name),
    (2, REVELATION.name),
    (2, EMPTY_HAND_SHIELD.name),
];

/// Few enough cards to order in [`crate::facade::Small`], of two names, since cards alike are
/// not asked about.
const FEW: &Decklist = &[(6, LAND.name), (6, SPELL_A.name), (1, ORDERER.name)];

/// Sixty cards and no land among them, a full library in [`crate::facade::Small`].
const NO_LANDS: &Decklist = &[(59, SPELL_A.name), (1, SPY.name)];

/// Puts a spell, then a spell, then a land on top of `player`'s library, and returns them top
/// first, with the card under them.
fn land_third_from_top(g: &mut Game, player: crate::facade::ids::Seat) -> ([Slot; 3], Slot) {
    let under = g.on_top(player, SPELL_A.name);
    let land = g.on_top(player, LAND.name);
    let second = g.on_top(player, SPELL_A.name);
    let first = g.on_top(player, SPELL_A.name);
    ([first, second, land], under)
}

#[test]
fn every_card_down_to_the_land_is_revealed_and_put_into_the_graveyard() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let spy = g.give(me, SPY.name, Zone::Hand);
    let (revealed, under) = land_third_from_top(&mut g, them);

    g.pick(cast(spy));
    g.pass_both();

    for card in revealed {
        assert_eq!(g.s.object(card).zone(), Zone::Graveyard);
    }
    assert_eq!(g.s.object(under).zone(), Zone::Library);
    assert_eq!(g.s.library_cards_from_top(them).next(), Some(under));
    assert_eq!(g.s.player(me).life(), 21);
}

#[test]
fn the_land_is_the_last_card_revealed_and_the_one_that_matched() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let druid = g.give(me, DRUID.name, Zone::Hand);
    let ([first, second, land], under) = land_third_from_top(&mut g, me);

    g.pick(cast(druid));
    g.pass_both();

    assert_eq!(g.s.object(land).zone(), Zone::Exile);
    for card in [first, second, under] {
        assert_eq!(g.s.object(card).zone(), Zone::Library);
    }
}

#[test]
fn a_library_without_a_land_is_revealed_whole_and_put_into_the_graveyard() {
    let mut g = Game::with(&CARDS, NO_LANDS, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let spy = g.give(me, SPY.name, Zone::Hand);
    // A hand of no lands was sent back while the game began: it goes back into the library.
    for card in g.s.graveyard(them).to_vec() {
        g.s.move_object(&mut Sink::off(), card, Zone::Library, Place::Bottom)
            .unwrap();
    }
    let library: Vec<_> = g.s.library_cards_from_top(them).collect();
    assert_eq!(library.len(), 60);

    g.pick(cast(spy));
    g.pass_both();

    assert_eq!(g.s.outcome(), None);
    assert_eq!(g.s.library_cards_from_top(them).next(), None);
    for &card in &library {
        assert_eq!(g.s.object(card).zone(), Zone::Graveyard);
    }
    assert_eq!(g.s.player(me).life(), 21);
}

#[test]
fn an_empty_library_reveals_nothing_and_the_effect_goes_on() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let spy = g.give(me, SPY.name, Zone::Hand);
    let library: Vec<_> = g.s.library_cards_from_top(them).collect();
    for card in library {
        g.s.move_object(&mut Sink::off(), card, Zone::Exile, Place::Top)
            .unwrap();
    }

    g.pick(cast(spy));
    g.pass_both();

    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.outcome(), None);
    assert!(g.s.graveyard(them).is_empty());
    assert_eq!(g.s.player(me).life(), 21);
}

#[test]
fn both_players_see_every_revealed_card() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let druid = g.give(me, DRUID.name, Zone::Hand);
    let (revealed, under) = land_third_from_top(&mut g, me);
    for card in revealed {
        assert!(!g.s.knows(them, card));
    }

    g.pick(cast(druid));
    g.pass_both();

    for card in revealed {
        assert!(g.s.knows(me, card) && g.s.knows(them, card));
    }
    assert!(!g.s.knows(them, under));
}

/// The library holds no planeswalker, so all of it is revealed and its player orders it.
#[test]
fn the_rest_is_put_on_the_bottom_in_an_order_its_player_chooses() {
    let mut g = Game::with(&CARDS, FEW, Profile::EXACT);
    let me = g.me;
    let spell = g.give(me, ORDERER.name, Zone::Hand);
    let cards = g.s.library(me).len();

    g.pick(cast(spell));
    g.pass_both();
    // The order is asked before the spell finishes.
    assert!(g.is_paused());
    while g.is_paused() {
        g.choose(Choice(0));
    }

    assert_eq!(g.s.library(me).len(), cards);
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

#[test]
fn damage_is_dealt_before_ordering_the_rest_on_the_bottom() {
    let mut g = Game::with(&CARDS, REVELATION_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, REVELATION.name, Zone::Hand);
    let under = g.on_top(me, SPELL_A.name);
    let found = g.on_top(me, THREE_DROP.name);
    let second = g.on_top(me, LAND_B.name);
    let first = g.on_top(me, LAND.name);

    g.pick(cast(spell));
    g.pick(Opt::Player(them));
    g.pass_both();

    assert!(g.is_paused());
    while g.is_paused() {
        g.choose(Choice(0));
    }

    assert_eq!(g.s.player(them).life(), 17);
    assert_eq!(g.s.object(found).zone(), Zone::Hand);
    let library: Vec<_> = g.s.library_cards_from_top(me).collect();
    assert_eq!(library.first(), Some(&under));
    let bottom = &library[library.len() - 2..];
    assert!(bottom.contains(&first) && bottom.contains(&second));
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

#[test]
fn damage_prevention_reads_hand_before_revealed_card_moves() {
    let mut g = Game::with(&CARDS, REVELATION_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, EMPTY_HAND_SHIELD.name, Zone::Battlefield);
    let in_hand: Vec<_> = crate::fixture_slots(g.s.zone(ZoneKey::Of(me, Zone::Hand))).collect();
    for card in in_hand {
        g.s.move_object(&mut Sink::off(), card, Zone::Exile, Place::Top)
            .unwrap();
    }
    let spell = g.give(me, REVELATION.name, Zone::Hand);
    let found = g.on_top(me, THREE_DROP.name);
    let second = g.on_top(me, LAND_B.name);
    let first = g.on_top(me, LAND.name);

    g.pick(cast(spell));
    g.pick(Opt::Player(them));
    g.pass_both();
    while g.is_paused() {
        g.choose(Choice(0));
    }

    // The shield saw an empty hand during damage, then the nonland card moved to hand.
    assert_eq!(g.s.player(them).life(), 20);
    assert_eq!(g.s.object(found).zone(), Zone::Hand);
    let library: Vec<_> = g.s.library_cards_from_top(me).collect();
    let bottom = &library[library.len() - 2..];
    assert!(bottom.contains(&first) && bottom.contains(&second));
}

#[test]
fn no_nonland_deals_zero_damage_and_orders_all_revealed_cards() {
    let mut g = Game::with(&CARDS, REVELATION_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, REVELATION.name, Zone::Hand);
    let second = g.on_top(me, LAND_B.name);
    let first = g.on_top(me, LAND.name);
    for card in g.s.library_cards_from_top(me).collect::<Vec<_>>() {
        if card != first && card != second {
            g.s.move_object(&mut Sink::off(), card, Zone::Exile, Place::Top)
                .unwrap();
        }
    }
    let hand_before = g.s.hand_size(me) - 1;

    g.pick(cast(spell));
    g.pick(Opt::Player(them));
    g.pass_both();

    assert!(g.is_paused());
    assert_eq!(g.s.player(them).life(), 20);
    while g.is_paused() {
        g.choose(Choice(0));
    }

    assert_eq!(g.s.hand_size(me), hand_before);
    let library: Vec<_> = g.s.library_cards_from_top(me).collect();
    assert_eq!(library.len(), 2);
    assert!(library.contains(&first) && library.contains(&second));
}
