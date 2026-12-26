//! Permissions to play one of several cards (`CastTerms::once` with `CastTerms::played`), to pay life
//! equal to a spell's mana value rather than its mana cost (`CastTerms::pay_life_mana_value`) and to
//! spend mana as though it were mana of any color (`CastTerms::any_color`), with test-only cards.

use vellum_card::effect::build::{
    exile, permit_cast, search_zones, sequence, those, top_of_library, you,
};
use vellum_card::prelude::{
    Ability, CardDef, CastTerms, Castings, Cost, CostPart, Duration, Face, FaceIx, Filter, Found,
    ManaColor, ManaSet, Objects, Types, card, mana,
};
use vellum_card::{ObjectAbility, SourceBound};
use vellum_kernel::zone::Place;

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "{0}: Exile the top two cards of your library. Until end of turn, you may play one of those cards.
/// If you cast a spell this way, pay life equal to its mana value rather than paying its mana cost."
static SCION: CardDef = card(
    "Test Scion",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().pay_life_mana_value().once(),
            ),
        ]))])],
);

/// "{0}: Exile the top two cards of your library. For as long as you control this, you may play one
/// of those cards, and you may spend mana as though it were mana of any color to cast it."
static SPIDER: CardDef = card(
    "Test Spider",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::WhileSource(SourceBound::YOU_CONTROL),
                CastTerms::PLAIN.played().any_color().once(),
            ),
        ]))])],
);

/// "{0}: Exile the top three cards of your library. You may play up to two of those cards this turn.
/// Each land played this way enters tapped."
static MARCH: CardDef = card(
    "Test March",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 3)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().lands_entering_tapped().up_to(2),
            ),
        ]))])],
);

/// "{0}: Exile the top two cards of your library. You may play those cards this turn. If you do,
/// it enters tapped."
static RIMESTAFF: CardDef = card(
    "Test Rimestaff",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().permanents_entering_tapped(),
            ),
        ]))])],
);

/// "{0}: Search your hand and library for any number of instant and artifact cards and exile them. You
/// may play one of the exiled cards this turn."
static FINDER: CardDef = card(
    "Test Finder",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            search_zones(
                you(),
                &you(),
                &[Zone::Hand, Zone::Library],
                Filter::Types(Types::INSTANT.union(Types::ARTIFACT)),
                Found::Exile,
            ),
            permit_cast(
                you(),
                Objects::ExiledThisWay,
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().any_color().once(),
            ),
        ]))])],
);

/// "{T}: Add {C}."
static WASTES: CardDef = card(
    "Test Wastes",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);

/// A {1}{U}{U} creature, "As an additional cost to cast this spell, pay 2 life."
static DEAR: CardDef = card(
    "Test Dear Creature",
    &[Face::EMPTY
        .cost(mana("{1}{U}{U}"))
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .additional_cost(&[CostPart::Life(2)])],
);

/// A {U}{C} creature.
static ODD: CardDef = card(
    "Test Odd Creature",
    &[Face::EMPTY
        .cost(mana("{U}{C}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

/// A {X}{U} artifact.
static X_ARTIFACT: CardDef = card(
    "Test X Artifact",
    &[Face::EMPTY.cost(mana("{X}{U}")).types(Types::ARTIFACT)],
);

/// A {0} artifact.
static TRINKET: CardDef = card(
    "Test Trinket",
    &[Face::EMPTY.cost(mana("{0}")).types(Types::ARTIFACT)],
);

/// A {0} instant that does nothing.
static SPARK: CardDef = card(
    "Test Spark",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()])],
);

static CARDS: CardTable = CardTable::new(&[
    &SCION,
    &SPIDER,
    &MARCH,
    &FINDER,
    &RIMESTAFF,
    &WASTES,
    &DEAR,
    &ODD,
    &X_ARTIFACT,
    &SPARK,
    &TRINKET,
    &LAND,
]);

const DECK: &Decklist = &[
    (2, SCION.name),
    (2, SPIDER.name),
    (2, MARCH.name),
    (2, FINDER.name),
    (2, RIMESTAFF.name),
    (4, WASTES.name),
    (4, DEAR.name),
    (4, ODD.name),
    (4, X_ARTIFACT.name),
    (4, SPARK.name),
    (2, TRINKET.name),
    (20, LAND.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn cast(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

fn offered(g: &mut Game, opt: Opt) -> bool {
    index_of(&g.current(), opt).is_some()
}

/// Puts `names` on top of the library and resolves the ability of `source`, which exiles them.
fn exiles<const N: usize>(g: &mut Game, source: Slot, names: [&str; N]) -> [Slot; N] {
    let cards = names.map(|name| g.on_top(g.me, name));
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    for card in cards {
        assert_eq!(g.s.object(card).zone(), Zone::Exile);
    }
    cards
}

#[test]
fn a_spell_costs_its_mana_value_in_life_beside_its_other_costs() {
    let mut g = game();
    let me = g.me;
    let scion = g.give(me, SCION.name, Zone::Battlefield);
    let [dear, land] = exiles(&mut g, scion, [DEAR.name, LAND.name]);
    g.pick(cast(dear, Castings::FREE));
    assert_eq!(g.s.player(me).life(), 15, "three for its mana, and two");
    assert!(!offered(&mut g, Opt::PlayLand(land)));
    g.pass_both();
    assert_eq!(g.s.object(dear).zone(), Zone::Battlefield);
    assert!(!offered(&mut g, Opt::PlayLand(land)), "one card was played");
    assert_eq!(g.s.cast_permissions().count(), 0);
}

/// Mana never pays for the spell, though the player has enough of it.
#[test]
fn a_spell_paid_with_life_is_not_offered_for_its_mana_cost() {
    let mut g = game();
    let me = g.me;
    let scion = g.give(me, SCION.name, Zone::Battlefield);
    let [spark, artifact] = exiles(&mut g, scion, [SPARK.name, X_ARTIFACT.name]);
    assert!(!offered(&mut g, cast(spark, Castings::NONE)));
    assert!(offered(&mut g, cast(spark, Castings::FREE)));
    // X is 0, so the mana value is 1.
    g.pick(cast(artifact, Castings::FREE));
    assert_eq!(g.s.player(me).life(), 19);
    g.pass_both();
    assert_eq!(g.s.object(artifact).zone(), Zone::Battlefield);
}

#[test]
fn a_player_without_the_life_is_not_offered_the_spell() {
    for (life, castable) in [(4, false), (5, true)] {
        let mut g = game();
        let me = g.me;
        let scion = g.give(me, SCION.name, Zone::Battlefield);
        g.s.board().set_life(me, life);
        let [dear, _] = exiles(&mut g, scion, [DEAR.name, LAND.name]);
        assert_eq!(
            offered(&mut g, cast(dear, Castings::FREE)),
            castable,
            "{life} life"
        );
    }
}

/// A land costs no life, and is the one card played. The permission of a second activation is
/// another.
#[test]
fn a_land_costs_no_life_and_uses_up_the_permission() {
    let mut g = game();
    let me = g.me;
    let scion = g.give(me, SCION.name, Zone::Battlefield);
    let [first, _] = exiles(&mut g, scion, [SPARK.name, DEAR.name]);
    let [spark, land] = exiles(&mut g, scion, [SPARK.name, LAND.name]);
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
    assert_eq!(g.s.player(me).life(), 20);
    assert!(!offered(&mut g, cast(spark, Castings::FREE)));
    assert!(offered(&mut g, cast(first, Castings::FREE)));
}

/// The land counts as one of two cards, and enters tapped as the permission that it uses up says.
#[test]
fn a_land_and_a_spell_are_two_cards() {
    for names in [
        [LAND.name, SPARK.name, SPARK.name],
        [SPARK.name, LAND.name, SPARK.name],
    ] {
        let mut g = game();
        let march = g.give(g.me, MARCH.name, Zone::Battlefield);
        let cards = exiles(&mut g, march, names);
        for (name, card) in names.into_iter().zip(cards).take(2) {
            if name == LAND.name {
                g.pick(Opt::PlayLand(card));
                assert!(g.s.object(card).is_tapped());
            } else {
                g.pick(cast(card, Castings::NONE));
                g.pass_both();
            }
        }
        assert!(
            !offered(&mut g, cast(cards[2], Castings::NONE)),
            "{names:?}"
        );
        assert_eq!(g.s.cast_permissions().count(), 0);
    }
}

/// A land and a permanent spell played under the permission both enter tapped. The same card
/// cast from hand does not.
#[test]
fn a_permanent_played_this_way_enters_tapped() {
    let mut g = game();
    let me = g.me;
    let staff = g.give(me, RIMESTAFF.name, Zone::Battlefield);
    let [trinket, land] = exiles(&mut g, staff, [TRINKET.name, LAND.name]);
    g.pick(Opt::PlayLand(land));
    assert!(g.s.object(land).is_tapped());
    let in_hand = g.give(me, TRINKET.name, Zone::Hand);
    for (card, tapped) in [(trinket, true), (in_hand, false)] {
        g.pick(cast(card, Castings::NONE));
        g.pass_both();
        assert_eq!(g.s.object(card).zone(), Zone::Battlefield);
        assert_eq!(g.s.object(card).is_tapped(), tapped);
    }
}

/// White mana pays {U}, and not {C}.
#[test]
fn mana_as_though_of_any_color_pays_colored_symbols_alone() {
    let mut g = game();
    let me = g.me;
    let spider = g.give(me, SPIDER.name, Zone::Battlefield);
    let [odd, dear] = exiles(&mut g, spider, [ODD.name, DEAR.name]);
    for _ in 0..2 {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    assert!(!offered(&mut g, cast(odd, Castings::NONE)));
    let in_hand = g.give(me, ODD.name, Zone::Hand);
    g.give(me, WASTES.name, Zone::Battlefield);
    assert!(offered(&mut g, cast(odd, Castings::NONE)));
    assert!(offered(&mut g, cast(dear, Castings::NONE)));
    assert!(!offered(&mut g, cast(in_hand, Castings::NONE)));
    g.pick(cast(dear, Castings::NONE));
    while g.current().kind != crate::facade::DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    assert!(!offered(&mut g, cast(odd, Castings::NONE)));
    g.pass_both();
    assert_eq!(g.s.object(dear).zone(), Zone::Battlefield);
}

/// The cards that a search exiled were "exiled this way", and only those.
#[test]
fn a_card_that_a_search_exiled_may_be_played() {
    let mut g = game();
    let me = g.me;
    let finder = g.give(me, FINDER.name, Zone::Battlefield);
    g.give(me, LAND.name, Zone::Battlefield);
    let spark = g.give(me, SPARK.name, Zone::Hand);
    let artifact = g.give(me, X_ARTIFACT.name, Zone::Hand);
    let elsewhere = g.give(me, SPARK.name, Zone::Exile);
    g.pick(Opt::Activate {
        slot: finder,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    for card in [spark, artifact] {
        g.pick(Opt::Object(card));
    }
    g.pick(Opt::Done);
    for card in [spark, artifact] {
        assert_eq!(g.s.object(card).zone(), Zone::Exile);
        assert!(offered(&mut g, cast(card, Castings::NONE)));
    }
    assert!(!offered(&mut g, cast(elsewhere, Castings::NONE)));
    g.pick(cast(spark, Castings::NONE));
    assert!(!offered(&mut g, cast(artifact, Castings::NONE)));
}

/// The permission ends as its source leaves the battlefield.
#[test]
fn a_permission_ends_with_its_source() {
    let mut g = game();
    let me = g.me;
    let spider = g.give(me, SPIDER.name, Zone::Battlefield);
    let [land, spark] = exiles(&mut g, spider, [LAND.name, SPARK.name]);
    assert!(offered(&mut g, Opt::PlayLand(land)));
    g.s.move_object(&mut Sink::off(), spider, Zone::Graveyard, Place::Top)
        .unwrap();
    assert!(!offered(&mut g, Opt::PlayLand(land)));
    assert!(!offered(&mut g, cast(spark, Castings::NONE)));
}
