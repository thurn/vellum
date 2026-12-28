//! "As long as the top card of your library is black" ([`Condition::CardIs`] of
//! [`Objects::LibraryTop`]): a static ability reads the card on top now ([CR 611.3a]), so each
//! change of which card that is, and its reveal, is read before a player decides anything.
//!
//! [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a

use vellum_card::effect::build::{draw, mill, shuffle, target};
use vellum_card::prelude::{
    Ability, CardDef, Colors, Face, Filter, Governed, Keywords, LayerSpec, ManaCost, Modification,
    Objects, PlayerRules, Players, RuleChange, TargetSpec, Types, When, card,
};
use vellum_card::{Amount, Condition, Effect};

use vellum_kernel::reference::Library;

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Continuous, Duration, LayerChange, Zone};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Profile};

const REVEALS: Ability = Ability::rule_change(&RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
    when: When::AsUsual,
});

/// "Play with the top card of your library revealed. As long as the top card of your library is
/// black, this creature gets +2/+1 and has flying."
static READER: CardDef = card(
    "Test Top Reader",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .abilities(&[
            REVEALS,
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::CardIs(
                    Objects::LibraryTop {
                        players: &Players::You,
                        count: &Amount::Fixed(1),
                    },
                    Filter::Colors(Colors::BLACK),
                )),
                modifications: &[
                    Modification::ModifyPt(2, 1),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
            }),
        ])],
);

/// "Play with the top card of your library revealed. Creatures you control that share a color with
/// the top card of your library get +1/+1."
static MATCHER: CardDef = card(
    "Test Top Matcher",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        REVEALS,
        Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: vellum_card::Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::SharesColorWithLibraryTop,
                ]),
            },
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])],
);

/// A creature that is white and black.
static HYBRID: CardDef = card(
    "Test Hybrid",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .colors(Colors::BLACK.union(Colors::WHITE))
        .power_toughness(3, 3)],
);

const fn free(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(abilities)
}

/// A black card.
static BLACK: CardDef = card(
    "Test Black Card",
    &[free(&[Ability::spell().effect(&Effect::NOTHING)]).colors(Colors::BLACK)],
);

/// Free sorcery: "Draw a card."
static DRAW: CardDef = card(
    "Test Draw",
    &[free(&[Ability::spell().effect(&draw(Players::You, 1))])],
);

/// Free sorcery: "Mill a card."
static MILL: CardDef = card(
    "Test Mill",
    &[free(&[Ability::spell().effect(&mill(Players::You, 1))])],
);

/// Free sorcery: "Shuffle your library."
static SHUFFLE: CardDef = card(
    "Test Shuffle",
    &[free(&[Ability::spell().effect(&shuffle(Players::You))])],
);

/// "You may cast spells from the top of your library."
static CASTER: CardDef = card(
    "Test Top Caster",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: false,
            },
            when: When::AsUsual,
        })])],
);

/// Free sorcery: "Target creature gets +0/+0 until end of turn.", whose target is chosen as it is
/// cast.
static TARGETING: CardDef = card(
    "Test Targeting",
    &[free(&[Ability::spell()
        .targeting(&[TargetSpec::creature()])
        .effect(&vellum_card::effect::build::modify(
            target(),
            &[Modification::ModifyPt(0, 0)],
            vellum_card::Duration::EndOfTurn,
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BEAR, &READER, &BLACK, &DRAW, &MILL, &SHUFFLE, &CASTER, &TARGETING,
]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Top Reader"),
    (6, "Test Black Card"),
    (2, "Test Draw"),
    (2, "Test Mill"),
    (2, "Test Shuffle"),
    (2, "Test Top Caster"),
    (2, "Test Targeting"),
];

/// A game in which the starting player controls the reader, with the cards named `tops` on top of
/// their library, the first of them uppermost.
fn game(tops: &[&str]) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let reader = g.give(g.me, READER.name, Zone::Battlefield);
    stack(&mut g, tops);
    (g, reader)
}

/// Puts the cards named `tops` on top of the library, the first of them uppermost. Each comes from
/// the bottom, so that the ones placed before it stay.
fn stack(g: &mut Game, tops: &[&str]) {
    let mut placed = Bitboard::EMPTY;
    for name in tops.iter().rev() {
        let slot = *(g.s.library(g.me).iter())
            .find(|&&slot| g.s.definition_name(&g.t, slot) == *name && !placed.contains(slot))
            .expect("a card of that name in the library");
        g.s.move_object(&mut Sink::off(), slot, Zone::Library, Place::Top)
            .unwrap();
        placed.insert(slot);
    }
}

/// Whether the reader has its bonus once a player decides something, which is all of it or none.
fn raised(g: &mut Game, reader: Slot) -> bool {
    g.decide();
    now_raised(g, reader)
}

fn now_raised(g: &Game, reader: Slot) -> bool {
    let d = g.s.derived(reader);
    let flies = d.keywords.contains(Keywords::FLYING);
    assert_eq!(
        (d.power, d.toughness),
        if flies { (5, 4) } else { (3, 3) },
        "both parts or neither"
    );
    flies
}

fn resolves(g: &mut Game, name: &str) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
}

/// Drawing or milling the top card has the ability read the one under it.
#[test]
fn a_card_drawn_or_milled_uncovers_the_next() {
    for name in [DRAW.name, MILL.name] {
        let (mut g, reader) = game(&[BLACK.name, LAND.name, BLACK.name]);
        // Both are in hand from the start: with nothing to cast, the players pass into combat.
        let mut spells = [0; 2].map(|_| g.give(g.me, name, Zone::Hand));
        // Of two cards alike, only the one in the lower slot is offered.
        spells.sort_unstable();
        let [first, second] = spells;
        assert!(raised(&mut g, reader), "{name}");
        g.pick(cast(first));
        g.pass_both();
        assert!(!raised(&mut g, reader), "{name}");
        g.pick(cast(second));
        g.pass_both();
        assert!(raised(&mut g, reader), "{name}");
    }
}

/// A shuffle changes the top card, and the reader follows whatever comes up.
#[test]
fn a_shuffle_is_read() {
    let mut seen = [false; 2];
    let (mut g, reader) = game(&[BLACK.name]);
    for _ in 0..40 {
        g.s.shuffle_library(g.me).unwrap();
        assert!(g.s.is_derived_stale());
        let up = raised(&mut g, reader);
        let top = *g.s.library(g.me).last().unwrap();
        assert_eq!(up, g.s.definition_name(&g.t, top) == BLACK.name);
        assert!(g.s.knows(g.them, top));
        seen[usize::from(up)] = true;
    }
    assert_eq!(seen, [true; 2], "both kinds of card came up");
    let (mut g, reader) = game(&[BLACK.name]);
    resolves(&mut g, SHUFFLE.name);
    let up = raised(&mut g, reader);
    let top = *g.s.library(g.me).last().unwrap();
    assert_eq!(up, g.s.definition_name(&g.t, top) == BLACK.name);
}

/// A card put on the bottom from the top, as a scry does, uncovers the next one.
#[test]
fn a_card_moved_within_the_library_is_read() {
    let (mut g, reader) = game(&[BLACK.name, LAND.name]);
    assert!(raised(&mut g, reader));
    let top = *g.s.library(g.me).last().unwrap();
    let card = g.s.card_in(g.s.object_ref(top), Library).unwrap();
    g.s.reorder_library(card, Place::Bottom).unwrap();
    assert!(g.s.is_derived_stale());
    assert!(!raised(&mut g, reader));
}

/// An empty library has no top card, so nothing is black.
#[test]
fn an_empty_library_has_no_black_card() {
    let (mut g, reader) = game(&[BLACK.name]);
    assert!(raised(&mut g, reader));
    let cards: Vec<Slot> = g.s.library(g.me).to_vec();
    for slot in cards {
        g.s.move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
            .unwrap();
    }
    assert!(g.s.library(g.me).is_empty());
    assert!(!raised(&mut g, reader));
}

/// "Your library" is that of the permanent's controller after layer 2, not its owner's, and the
/// opponent's top card says nothing.
#[test]
fn the_library_is_the_controllers() {
    let (mut g, reader) = game(&[BLACK.name]);
    g.on_top(g.them, LAND.name);
    assert!(raised(&mut g, reader));
    let permanent = g.s.permanent_at(reader).unwrap();
    let card = g.s.card_really_is(reader);
    let change = LayerChange::Control(g.them);
    g.s.start_effect(
        card,
        Continuous::Layer(permanent, change),
        Duration::Indefinite,
    )
    .unwrap();
    assert!(!raised(&mut g, reader));
    g.on_top(g.them, BLACK.name);
    assert!(raised(&mut g, reader));
}

/// While a spell is cast from the top of the library, the card under it is on top though no one has
/// seen it (see CR 401.5), so the reader reads it, and still does once it is revealed.
#[test]
fn a_spell_cast_from_the_top_uncovers_the_next_card() {
    let (mut g, reader) = game(&[]);
    g.give(g.me, CASTER.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    stack(&mut g, &[TARGETING.name, BLACK.name]);
    let spell = *g.s.library(g.me).last().unwrap();
    assert!(!raised(&mut g, reader));
    g.pick(cast(spell));
    g.current();
    assert!(now_raised(&g, reader));
    let next = *g.s.library(g.me).last().unwrap();
    assert!(!g.s.knows(g.them, next));
    g.pick_object(bear);
    assert!(raised(&mut g, reader));
    assert!(g.s.knows(g.them, next));
}

/// A game with no such permanent in play reads no library: a card drawn or a shuffle leaves the
/// layer results as they are.
#[test]
fn nothing_is_stale_with_no_reader() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.decide();
    g.s.shuffle_library(Seat::P0).unwrap();
    let top = *g.s.library(Seat::P0).last().unwrap();
    g.s.reveal(&mut Sink::off(), Seat::P0, top);
    assert!(!g.s.is_derived_stale());
}

static MATCHED: CardTable = CardTable::new(&[&LAND, &BEAR, &BLACK, &MATCHER, &HYBRID]);

const MATCHED_DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (6, "Test Black Card"),
    (2, "Test Top Matcher"),
    (4, "Test Hybrid"),
];

/// A static ability with no condition compares colors with the top card, and follows it: any shared
/// color is one bonus, and a colorless card gives none. The library is that of the player who
/// controls the ability.
#[test]
fn a_set_that_shares_a_color_with_the_top_card_follows_it() {
    let mut g = Game::with(&MATCHED, MATCHED_DECK, Profile::EXACT);
    let matcher = g.give(g.me, MATCHER.name, Zone::Battlefield);
    let [mine, theirs] = [g.me, g.them].map(|seat| g.give(seat, HYBRID.name, Zone::Battlefield));
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    stack(&mut g, &[HYBRID.name, LAND.name, BLACK.name]);
    g.on_top(g.them, LAND.name);
    for raised in [true, false, true] {
        g.decide();
        assert_eq!(g.s.derived(mine).power, if raised { 4 } else { 3 });
        assert_eq!(g.s.derived(theirs).power, 3);
        assert_eq!(g.s.derived(bear).power, 2, "it is neither black nor white");
        let top = *g.s.library(g.me).last().unwrap();
        let card = g.s.card_in(g.s.object_ref(top), Library).unwrap();
        g.s.reorder_library(card, Place::Bottom).unwrap();
        assert!(g.s.is_derived_stale());
    }
    stack(&mut g, &[LAND.name]);
    g.on_top(g.them, BLACK.name);
    let permanent = g.s.permanent_at(matcher).unwrap();
    let card = g.s.card_really_is(matcher);
    let change = LayerChange::Control(g.them);
    g.s.start_effect(
        card,
        Continuous::Layer(permanent, change),
        Duration::Indefinite,
    )
    .unwrap();
    g.decide();
    assert_eq!(g.s.derived(mine).power, 3);
    assert_eq!(g.s.derived(theirs).power, 4);
}
