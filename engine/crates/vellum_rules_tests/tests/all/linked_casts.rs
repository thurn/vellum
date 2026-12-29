//! Casting some of the cards exiled with a permanent ([`vellum_card::Governed::LinkedCast`]), as the
//! permanent is stolen, leaves and returns, and as the count that limits the spell changes.

use vellum_card::definition::{Shape, card_with_shape};
use vellum_card::effect::build::{
    exile, exile_linked, permanents, permit_cast, sequence, target, those, you,
};
use vellum_card::filter::Filter;
use vellum_card::target::TargetSpec;
use vellum_card::{
    Ability, Amount, CardDef, CastTerms, Castings, Cost, Duration, Face, FaceIx, Governed,
    LinkedCast, ObjectAbility, Players, RuleChange, Subtype, Subtypes, Types, When, mana,
};

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::casting::castable_from_exile;
use crate::facade::decision::DecisionKind;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "Once each turn, you may cast a spell with mana value less than or equal to the number of
/// creatures you control from among cards exiled with this creature this turn without paying its
/// mana cost."
static CAST_EXILED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::LinkedCast(&LinkedCast {
        this_turn: true,
        max: Some(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
        once: true,
        free: true,
        ..LinkedCast::PLAIN
    }),
    when: When::AsUsual,
};

/// A creature with "{0}: Exile target card from a graveyard." and [`CAST_EXILED`].
static KEEPER: CardDef = vellum_card::card(
    "Test Keeper",
    &[Face {
        cost: mana("{5}"),
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities: &[
            Ability::activated(Cost::of(mana("{0}"), &[]))
                .target(&TargetSpec::graveyard_card(Filter::Any))
                .effect(&exile_linked(target())),
            Ability::rule_change(&CAST_EXILED),
        ],
        ..Face::EMPTY
    }],
);

static NOTHING: [Ability; 1] = [Ability::spell()];
const fn sorcery(cost: vellum_card::ManaCost) -> Face {
    Face {
        cost,
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &NOTHING,
        ..Face::EMPTY
    }
}
static ONE: CardDef = vellum_card::card("Test One", &[sorcery(mana("{W}"))]);
static TWO: CardDef = vellum_card::card("Test Two", &[sorcery(mana("{1}{W}"))]);

/// An artifact with "{0}: Exile target card from a graveyard. You may cast it this turn as an
/// Adventure."
static GUIDE: CardDef = vellum_card::card(
    "Test Guide",
    &[Face {
        cost: mana("{5}"),
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::of(mana("{0}"), &[]))
            .target(&TargetSpec::graveyard_card(Filter::Any))
            .effect(&sequence(&[
                exile(target()),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.as_an_adventure(),
                ),
            ]))],
        ..Face::EMPTY
    }],
);

/// A {0} 2/2 with the {0} instant Test Errand as its Adventure.
static ERRANT: CardDef = card_with_shape(
    "Test Errant",
    Shape::Adventure,
    &[
        Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .for_shape(Shape::Adventure, FaceIx::FRONT),
        Face::EMPTY
            .named("Test Errand")
            .cost(mana("{0}"))
            .types(Types::INSTANT)
            .subtypes(Subtypes::of(&[Subtype::Adventure]))
            .abilities(&[Ability::spell()])
            .for_shape(Shape::Adventure, FaceIx::BACK),
    ],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &KEEPER, &ONE, &TWO, &GUIDE, &ERRANT]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (8, BEAR.name),
    (8, KEEPER.name),
    (12, ONE.name),
    (12, TWO.name),
    (4, GUIDE.name),
    (4, ERRANT.name),
];

/// A game in which the starting player controls a Test Keeper that has just exiled the cards
/// `named`, all of them the other player's. Each player has a land in hand, so that a main phase of
/// theirs is a decision.
fn keeping(named: &[&str]) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for player in [g.me, g.them] {
        g.give(player, LAND.name, Zone::Hand);
    }
    let keeper = g.give(g.me, KEEPER.name, Zone::Battlefield);
    let cards = (named.iter())
        .map(|name| exile_with(&mut g, keeper, name))
        .collect();
    (g, keeper, cards)
}

/// Exiles a card called `name` from the other player's graveyard with the ability of `source`.
fn exile_with(g: &mut Game, source: Slot, name: &str) -> Slot {
    let card = g.give(g.them, name, Zone::Graveyard);
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(0),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(card);
    }
    g.pass_both();
    assert_eq!(g.s.object(card).zone(), Zone::Exile);
    card
}

const fn free(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::FREE,
    }
}

#[test]
fn the_limit_is_counted_as_the_spell_is_cast_and_one_spell_is_cast_each_turn() {
    let (mut g, _, cards) = keeping(&[ONE.name, TWO.name, LAND.name]);
    let [one, two, land] = cards[..] else {
        panic!("three cards");
    };
    // The keeper is the one creature, and a land card is never cast.
    assert!(g.offers_cast(one));
    assert!(!g.offers_cast(two));
    assert!(!castable_from_exile(&g.s, &g.t, g.me).contains(land));
    assert!(castable_from_exile(&g.s, &g.t, g.them).is_empty());
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    assert!(g.offers_cast(two));
    g.s.move_object(&mut Sink::off(), bear, Zone::Graveyard, Place::Top)
        .unwrap();
    assert!(!g.offers_cast(two));
    g.give(g.me, BEAR.name, Zone::Battlefield);
    g.pick(free(two));
    g.pass_both();
    assert_eq!(g.s.object(two).zone(), Zone::Graveyard);
    assert!(!g.offers_cast(one));
}

#[test]
fn whoever_takes_the_permanent_casts_what_it_exiled() {
    let (mut g, keeper, cards) = keeping(&[ERRANT.name, ONE.name]);
    let (me, them) = (g.me, g.them);
    g.pick(free(cards[0]));
    g.pass_both();
    assert!(!g.offers_cast(cards[1]));
    // The turn has not ended, so the cards are still ones exiled this turn. The new controller has
    // cast none of them.
    g.s.board().set_controller(keeper, them);
    g.main(them);
    assert!(g.offers_cast(cards[1]));
    assert!(castable_from_exile(&g.s, &g.t, me).is_empty());
    g.pick(free(cards[1]));
    g.pass_both();
    assert_eq!(g.s.object(cards[1]).zone(), Zone::Graveyard);
}

#[test]
fn a_permanent_that_left_and_returned_exiled_nothing() {
    let (mut g, keeper, cards) = keeping(&[ONE.name]);
    assert!(g.offers_cast(cards[0]));
    for zone in [Zone::Exile, Zone::Battlefield] {
        g.s.move_object(&mut Sink::off(), keeper, zone, Place::Top)
            .unwrap();
    }
    assert!(!g.offers_cast(cards[0]));
    assert!(castable_from_exile(&g.s, &g.t, g.me).is_empty());
}

/// An effect that lets a card in exile be cast only as its second face goes on doing so while a
/// permanent that lets other cards in exile be cast is on the battlefield.
#[test]
fn an_effect_for_one_face_still_lets_that_face_be_cast() {
    let (mut g, _, _) = keeping(&[]);
    let guide = g.give(g.me, GUIDE.name, Zone::Battlefield);
    let errant = exile_with(&mut g, guide, ERRANT.name);
    g.pick(Opt::Cast {
        slot: errant,
        face: FaceIx::BACK,
        costs: Castings::NONE,
    });
    g.pass_both();
    assert!(g.s.stack().is_empty());
}
