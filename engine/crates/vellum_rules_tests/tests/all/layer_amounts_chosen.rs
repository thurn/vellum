//! Power and toughness defined by a chosen number, by whose turn it is and by the chosen player's
//! graveyard, a set that leaves out what an Aura enchants, and an effect that goes on after its
//! permanent has left, with test-only cards. A characteristic-defining ability works in every zone
//! ([CR 604.3]), so each size is read on the battlefield, in a hand and in a graveyard.
//!
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043

use vellum_card::ManaCost;
use vellum_card::phrases::{power_is, pt_are};
use vellum_card::prelude::{
    Ability, Amount, CardDef, Colors, Condition, Face, Filter, LayerSpec, Modification, Objects,
    Players, Subtype, Subtypes, Types, Zone as CardZone, card,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::format::Format;
use vellum_kernel::static_ability::Unapplied;
use vellum_kernel::table::TableError;

use super::LAND;
use super::cast::Game;
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Entry, Reason};
use crate::facade::state::{Continuous, Duration, Zone};
use crate::facade::{CardTable, Decklist, GameTable, Profile};

const CREATURES: Filter = Filter::Types(Types::CREATURE);
const YOURS: Filter = Filter::Whose(&Players::You);

const fn on_battlefield(filter: &'static [Filter]) -> Objects {
    Objects::All {
        zone: CardZone::Battlefield,
        filter: Filter::All(filter),
    }
}

const fn this(modifications: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications,
    }
}

/// "During your turn, 2 plus the number of Plains your opponents control. During turns other than
/// yours, 2."
const BY_TURN: Amount = Amount::If {
    condition: &Condition::TurnOf(Players::You),
    then: &Amount::Plus(
        2,
        &Amount::Count(&on_battlefield(&[
            Filter::Subtype(Subtype::Plains),
            Filter::Whose(&Players::EachOpponent),
        ])),
    ),
    otherwise: &Amount::Fixed(2),
};
static MOB: CardDef = card(
    "Test Mob",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::static_ability(&this(&[pt_are(
            &BY_TURN, &BY_TURN,
        )]))])],
);
/// "Power is equal to 1 plus the number of green creature cards in the chosen player's graveyard."
static HAUNT: CardDef = card(
    "Test Haunt",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 2)
        .abilities(&[Ability::static_ability(&this(&[power_is(&Amount::Plus(
            1,
            &Amount::Count(&Objects::InZoneOf {
                zone: CardZone::Graveyard,
                players: &Players::Chosen,
                filter: Filter::All(&[Filter::Colors(Colors::GREEN), CREATURES]),
            }),
        ))]))])],
);
/// "Power is equal to the last chosen number and its toughness is equal to 7 minus that number."
static NUMBERED: CardDef = card(
    "Test Numbered",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 7)
        .abilities(&[Ability::static_ability(&this(&[pt_are(
            &Amount::ChosenNumber,
            &Amount::Difference(&Amount::Fixed(7), &Amount::ChosenNumber),
        )]))])],
);
/// "Each noncreature artifact loses all abilities and becomes an artifact creature with power and
/// toughness each equal to its mana value. If this enchantment leaves the battlefield, this effect
/// continues until end of turn."
static SONG: CardDef = card(
    "Test Song",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: on_battlefield(&[Filter::Types(Types::ARTIFACT), Filter::Not(&CREATURES)]),
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(
                    &Amount::ManaValue(Objects::Those),
                    &Amount::ManaValue(Objects::Those),
                ),
            ],
        })
        .lingering()])],
);
/// "Each other enchantment loses all abilities."
static SILENCE: CardDef = card(
    "Test Silence",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: on_battlefield(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Not(&Filter::OneOf(&Objects::This)),
            ]),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);
static RELIC: CardDef = card(
    "Test Relic",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::generic(3))
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: on_battlefield(&[CREATURES, YOURS]),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        })])],
);
/// "Enchant creature. Other creatures you control get -1/-1."
static BLIGHT: CardDef = card(
    "Test Blight",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: on_battlefield(&[
                CREATURES,
                YOURS,
                Filter::Not(&Filter::OneOf(&Objects::AttachedTo)),
            ]),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        })])],
);
static GREEN: CardDef = card(
    "Test Green",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .cost(ManaCost::new(1, [0, 0, 0, 0, 1, 0]))
        .colors(Colors::GREEN)
        .power_toughness(3, 3)],
);
/// "All cards that aren't on the battlefield, spells, and permanents are green in addition to their
/// other colors."
static PAINTER: CardDef = card(
    "Test Painter",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::Any),
            condition: None,
            modifications: &[Modification::AddColors(Colors::GREEN)],
        })])],
);
static CARDS: CardTable = CardTable::new(&[
    &LAND, &MOB, &HAUNT, &NUMBERED, &SONG, &SILENCE, &RELIC, &BLIGHT, &GREEN, &PAINTER,
]);
const DECK: &Decklist = &[
    (24, "Test Land"),
    (4, "Test Mob"),
    (4, "Test Haunt"),
    (4, "Test Numbered"),
    (4, "Test Song"),
    (4, "Test Silence"),
    (4, "Test Relic"),
    (4, "Test Blight"),
    (4, "Test Green"),
    (4, "Test Painter"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn size(g: &mut Game, slot: Slot) -> (i32, i32) {
    g.current();
    (
        i32::from(g.s.power(&g.t, slot)),
        i32::from(g.s.toughness(&g.t, slot)),
    )
}

/// Moves permanents to their owners' graveyards at once, as an effect does.
fn leave(g: &mut Game, slots: &[Slot]) {
    g.current();
    let batch = slots.iter().copied().collect::<Bitboard>();
    event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        batch,
        Zone::Graveyard,
        Reason::Effect,
        Entry::default(),
    )
    .unwrap();
}

/// "Your" is the controller on the battlefield and the owner elsewhere, and the size changes as the
/// turn does.
#[test]
fn a_size_said_by_turn_follows_whose_turn_it_is_in_every_zone() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = [Zone::Battlefield, Zone::Hand, Zone::Graveyard].map(|z| g.give(me, "Test Mob", z));
    let theirs = g.give(them, "Test Mob", Zone::Battlefield);
    g.give(them, "Test Land", Zone::Battlefield);
    g.give(them, "Test Land", Zone::Battlefield);
    g.give(me, "Test Land", Zone::Battlefield);
    let my_turn = g.s.turn().active() == me;
    for turn in [my_turn, !my_turn] {
        let expected = if turn { (4, 4) } else { (2, 2) };
        for slot in mine {
            assert_eq!(size(&mut g, slot), expected);
        }
        let other = if turn { (2, 2) } else { (3, 3) };
        assert_eq!(size(&mut g, theirs), other);
        g.s.begin_turn(&g.t).unwrap();
    }
}

/// Only the chosen player's graveyard counts, by the printed colors of its cards. A permanent that
/// chose nobody and a card in a hand count nothing.
#[test]
fn a_power_counts_green_creatures_in_the_chosen_players_graveyard() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let haunts = [Zone::Battlefield, Zone::Battlefield, Zone::Hand]
        .map(|zone| g.give(me, "Test Haunt", zone));
    g.s.link_chosen(haunts[0], ChosenValue::Player(them))
        .unwrap();
    assert_eq!(size(&mut g, haunts[0]), (1, 2));
    g.give(them, "Test Green", Zone::Graveyard);
    g.give(them, "Test Mob", Zone::Graveyard);
    g.give(me, "Test Green", Zone::Graveyard);
    assert_eq!(haunts.map(|slot| size(&mut g, slot).0), [2, 1, 1]);
    g.give(them, "Test Green", Zone::Graveyard);
    assert_eq!(size(&mut g, haunts[0]), (3, 2));
    // An effect that makes every card green reaches the graveyard before layer 7 counts there.
    g.give(me, "Test Painter", Zone::Battlefield);
    assert_eq!(size(&mut g, haunts[0]), (4, 2));
}

/// Each permanent reads the number it chose last, and one that chose none reads 0.
#[test]
fn a_size_follows_the_last_number_its_permanent_chose() {
    let mut g = game();
    let me = g.me;
    let [chose, other, hand, grave] = [
        Zone::Battlefield,
        Zone::Battlefield,
        Zone::Hand,
        Zone::Graveyard,
    ]
    .map(|zone| g.give(me, "Test Numbered", zone));
    for (n, expected) in [(5, (5, 2)), (0, (0, 7)), (6, (6, 1))] {
        g.s.link_chosen(chose, ChosenValue::Number(n)).unwrap();
        assert_eq!(size(&mut g, chose), expected);
        for slot in [other, hand, grave] {
            assert_eq!(size(&mut g, slot), (0, 7));
        }
    }
}

/// The enchanted creature is left out whoever controls it, so one that an opponent controls leaves
/// all of yours changed.
#[test]
fn an_aura_changes_your_creatures_other_than_the_one_it_enchants() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = [me, me].map(|player| g.give(player, "Test Green", Zone::Battlefield));
    let theirs = g.give(them, "Test Green", Zone::Battlefield);
    let aura = g.give(me, "Test Blight", Zone::Battlefield);
    for (host, expected) in [
        (mine[0], [(3, 3), (2, 2), (3, 3)]),
        (theirs, [(2, 2), (2, 2), (3, 3)]),
        (mine[1], [(2, 2), (3, 3), (3, 3)]),
    ] {
        let (attachment, to) = (
            g.s.permanent_at(aura).unwrap(),
            g.s.permanent_at(host).unwrap(),
        );
        g.s.attach(attachment, to);
        let sizes = [mine[0], mine[1], theirs].map(|slot| size(&mut g, slot));
        assert_eq!(sizes, expected);
    }
}

/// The effect goes on until the turn ends. It finds the artifacts that arrive later too, and an
/// artifact that leaves with the enchantment, or a second one that stays, changes nothing.
#[test]
fn an_effect_goes_on_until_end_of_turn_after_its_permanent_leaves() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let relic = g.give(me, "Test Relic", Zone::Battlefield);
    let ally = g.give(me, "Test Green", Zone::Battlefield);
    assert_eq!(size(&mut g, ally), (4, 4));
    let songs = [me, them].map(|player| g.give(player, "Test Song", Zone::Battlefield));
    let is_creature = |g: &mut Game, slot| {
        g.current();
        g.s.types(&g.t, slot).intersects(Types::CREATURE)
    };
    assert!(is_creature(&mut g, relic));
    assert_eq!(size(&mut g, relic), (3, 3));
    assert_eq!(size(&mut g, ally), (3, 3));
    for song in songs {
        leave(&mut g, &[song]);
        assert!(is_creature(&mut g, relic));
        assert_eq!(size(&mut g, relic), (3, 3));
        assert_eq!(size(&mut g, ally), (3, 3), "the artifact has no abilities");
    }
    let late = g.give(them, "Test Relic", Zone::Battlefield);
    assert!(is_creature(&mut g, late));
    g.s.expire(Duration::EndOfTurn);
    assert!(!is_creature(&mut g, relic) && !is_creature(&mut g, late));
    assert_eq!(size(&mut g, ally), (4, 4));
}

/// Two that leave at once each start their effect, and so does one that leaves with an artifact.
#[test]
fn effects_go_on_when_their_permanents_leave_together() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let relics = [me, them].map(|player| g.give(player, "Test Relic", Zone::Battlefield));
    let songs = [me, them].map(|player| g.give(player, "Test Song", Zone::Battlefield));
    leave(&mut g, &[songs[0], songs[1], relics[0]]);
    assert_eq!(size(&mut g, relics[1]), (3, 3));
    assert_eq!(g.s.lingering_effects().count(), 2);
    g.s.expire(Duration::EndOfTurn);
    assert_eq!(g.s.lingering_effects().count(), 0);
}

/// Has the permanent in `slot` become a copy of the one in `of`.
fn become_copy(g: &mut Game, slot: Slot, of: Slot) {
    g.current();
    let (object, values) = (g.s.object_ref(slot), g.s.copiable(of));
    let source = g.s.copiable(of).record(&g.t).0;
    g.s.start_effect(
        source,
        Continuous::Copy(object, values),
        Duration::Indefinite,
    )
    .unwrap();
}

/// A permanent that becomes a copy chose nothing itself, whatever its original chose
/// (see CR 607.2d), and counts turns and lands for its own controller.
#[test]
fn a_copy_reads_its_own_choice_and_its_own_controller() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let numbered = g.give(me, "Test Numbered", Zone::Battlefield);
    let haunt = g.give(me, "Test Haunt", Zone::Battlefield);
    let mob = g.give(me, "Test Mob", Zone::Battlefield);
    g.s.link_chosen(numbered, ChosenValue::Number(5)).unwrap();
    g.s.link_chosen(haunt, ChosenValue::Player(them)).unwrap();
    g.give(them, "Test Green", Zone::Graveyard);
    g.give(them, "Test Land", Zone::Battlefield);
    let copies = [numbered, haunt, mob].map(|of| {
        let slot = g.give(them, "Test Green", Zone::Battlefield);
        become_copy(&mut g, slot, of);
        slot
    });
    assert_eq!(size(&mut g, numbered), (5, 2));
    assert_eq!(size(&mut g, haunt), (2, 2));
    assert_eq!(size(&mut g, copies[0]), (0, 7));
    assert_eq!(size(&mut g, copies[1]), (1, 2));
    assert_eq!(size(&mut g, copies[2]), (2, 2));
    let mine = if g.s.turn().active() == me { 3 } else { 2 };
    assert_eq!(size(&mut g, mob), (mine, mine));
}

/// A copy of the enchantment has the ability too, so its effect goes on as the copy leaves, though
/// the card that leaves is another one.
#[test]
fn the_effect_of_a_copy_goes_on_after_the_copy_leaves() {
    let mut g = game();
    let me = g.me;
    let relic = g.give(me, "Test Relic", Zone::Battlefield);
    let song = g.give(me, "Test Song", Zone::Hand);
    let copy = g.give(me, "Test Painter", Zone::Battlefield);
    become_copy(&mut g, copy, song);
    assert_eq!(size(&mut g, relic), (3, 3));
    leave(&mut g, &[copy]);
    assert_eq!(size(&mut g, relic), (3, 3));
    g.s.expire(Duration::EndOfTurn);
    g.current();
    assert!(!g.s.types(&g.t, relic).intersects(Types::CREATURE));
}

/// The effect began in layer 4, so taking the ability away in layer 6 neither stops it nor keeps it
/// from going on (see CR 613.6).
#[test]
fn an_ability_taken_away_in_layer_6_goes_on_too() {
    let mut g = game();
    let me = g.me;
    let relic = g.give(me, "Test Relic", Zone::Battlefield);
    let song = g.give(me, "Test Song", Zone::Battlefield);
    g.give(me, "Test Silence", Zone::Battlefield);
    assert_eq!(size(&mut g, relic), (3, 3));
    leave(&mut g, &[song]);
    assert_eq!(size(&mut g, relic), (3, 3));
    assert!(g.s.types(&g.t, relic).intersects(Types::CREATURE));
}

/// An ability that reads its own permanent can't go on without it, so no game is played with one.
#[test]
fn the_table_refuses_a_lingering_ability_that_reads_its_permanent() {
    static BAD: CardDef = card(
        "Test Bad Song",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::AddTypes(Types::CREATURE)],
            })
            .lingering()])],
    );
    static BAD_CARDS: CardTable = CardTable::new(&[&LAND, &BAD]);
    let table = GameTable::new(
        Format::CONSTRUCTED,
        &BAD_CARDS,
        [&[(1, "Test Bad Song")], &[(1, "Test Land")]],
    );
    assert_eq!(
        table.err(),
        Some(TableError::Static {
            card: "Test Bad Song",
            unapplied: Unapplied::Lingering
        })
    );
}
