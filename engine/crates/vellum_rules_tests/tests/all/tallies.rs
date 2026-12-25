//! The turn counts the table keeps at places only for a game whose cards read them: the life
//! each player gained (CR 119.9: gaining 0 life is no life gain event), the creatures each
//! player controlled that died (CR 700.4), the permanent cards put into each player's
//! graveyard (CR 700.11, "descended") and the crimes each player committed (CR 700.13). The
//! first tests ask the table for their places ([`GameTable::read_tallies`]) and read them with
//! `State::counted`; the last ones play cards whose abilities read them through
//! `Amount::Tally`, so the table gives the places those cards read.

use vellum_card::effect::build::{
    create_tokens, deal_damage_to_any_target, draw, gain_life, if_then, lose_life, modify, target,
    you,
};
use vellum_card::phrases::{
    a_player_cast_at_least_last_turn, no_spells_last_turn, you_descended, you_gained_life_at_least,
};
use vellum_card::{
    Amount, Comparison, Condition, Duration, Effect, LayerSpec, Modification, Objects, Players,
    Span, Tally, TargetSpec, ZoneMoves,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Entry, Reason};
use crate::facade::state::{Count, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, GameTable, Opt, Profile};

/// A sorcery with no mana cost that does `effect`.
macro_rules! sorcery {
    ($name:literal, $effect:expr) => {
        CardDef {
            name: $name,
            shape: vellum_card::definition::Shape::Single,
            tokens: &[],
            faces: &[Face {
                types: Types::SORCERY,
                abilities: &[Ability::spell().effect(&$effect)],
                has_mana_cost: true,
                ..Face::EMPTY
            }],
        }
    };
}

static SALVE: CardDef = sorcery!("Test Salve", gain_life(you(), 2));
static MEND: CardDef = sorcery!("Test Mend", gain_life(you(), 1));
static NOTHING: CardDef = sorcery!("Test Nothing", gain_life(you(), 0));
static BLEED: CardDef = sorcery!("Test Bleed", lose_life(you(), 5));

static SPIRIT: CardDef = CardDef {
    name: "Test Spirit Token",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Create a 1/1 Spirit creature token."
static SUMMON: CardDef = CardDef {
    tokens: &[&SPIRIT],
    ..sorcery!("Test Summon", create_tokens(you(), &SPIRIT, 1))
};

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Test Bolt deals 3 damage to any target", for no mana.
static BOLT: CardDef = CardDef {
    name: "Test Bolt",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::any_target()])
            .effect(&deal_damage_to_any_target(3))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Gain control of target permanent", for no mana.
static STEAL: CardDef = CardDef {
    name: "Test Steal",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::permanent(Filter::Any)])
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SALVE, &MEND, &NOTHING, &BLEED, &SUMMON, &BEAR, &BOLT, &STEAL,
]);

const DECK: &Decklist = &[
    (12, "Test Land"),
    (4, "Test Salve"),
    (4, "Test Mend"),
    (2, "Test Nothing"),
    (2, "Test Bleed"),
    (4, "Test Summon"),
    (6, "Test Bear"),
    (4, "Test Bolt"),
    (2, "Test Steal"),
];

/// The four new counts of this turn, and life gained of last turn: five places, as many as
/// `Small` keeps.
const READS: [(Count, Span); 5] = [
    (Count::LifeGained, Span::ThisTurn),
    (Count::CreaturesDied, Span::ThisTurn),
    (Count::Descended, Span::ThisTurn),
    (Count::Crimes, Span::ThisTurn),
    (Count::LifeGained, Span::LastTurn),
];

/// A game whose table keeps the counts of [`READS`], though none of its cards reads them.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let t: &mut GameTable = &mut g.t;
    t.read_tallies(&READS);
    g
}

fn tally(g: &Game, count: Count, player: Seat) -> u8 {
    g.s.counted(&g.t, count, Span::ThisTurn, player)
}

/// Casts the card named `name` from `player`'s library, aimed at `target` if it has one, and
/// lets it resolve. The only legal target is chosen with no decision.
fn cast_from_library(g: &mut Game, player: Seat, name: &str, target: Option<Opt>) -> Slot {
    let slot = g.give(player, name, Zone::Hand);
    g.pick(cast(slot));
    if let Some(target) = target
        && g.current().kind == DecisionKind::Target
    {
        match target {
            Opt::Object(slot) if g.decide().candidates.option(Choice(0)).is_none() => {
                g.pick_object(slot);
            }
            target => g.pick(target),
        }
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    // The state-based actions a resolution leaves to do happen before the next decision.
    g.current();
    slot
}

/// Puts the object in `slot` into its owner's graveyard, for `reason`.
fn to_graveyard(g: &mut Game, slot: Slot, reason: Reason) {
    event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        Bitboard::single(slot),
        Zone::Graveyard,
        reason,
        Entry::default(),
    )
    .unwrap();
}

#[test]
fn the_new_counts_are_kept_only_where_the_table_gives_them_a_place() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    cast_from_library(&mut g, me, "Test Salve", None);
    for (count, _) in READS {
        assert_eq!(g.t.tally_place(count, Span::ThisTurn), None);
        assert_eq!(tally(&g, count, me), 0);
    }
}

#[test]
fn life_gained_is_the_total_gained_whatever_was_lost_and_gaining_zero_adds_nothing() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    cast_from_library(&mut g, me, "Test Salve", None);
    cast_from_library(&mut g, me, "Test Bleed", None);
    cast_from_library(&mut g, me, "Test Mend", None);
    assert_eq!(tally(&g, Count::LifeGained, me), 3);
    cast_from_library(&mut g, me, "Test Nothing", None);
    assert_eq!(tally(&g, Count::LifeGained, me), 3);
    assert_eq!(tally(&g, Count::LifeGained, them), 0);
    // Life lost is kept only where a card reads it.
    assert_eq!(tally(&g, Count::LifeLost, me), 0);

    // The next turn, whoever's it is, begins with none gained, and keeps this one's as last
    // turn's; the turn after that forgets it.
    g.s.begin_turn(&g.t).unwrap();
    assert_eq!(tally(&g, Count::LifeGained, me), 0);
    assert_eq!(g.s.counted(&g.t, Count::LifeGained, Span::LastTurn, me), 3);
    g.s.begin_turn(&g.t).unwrap();
    assert_eq!(g.s.counted(&g.t, Count::LifeGained, Span::LastTurn, me), 0);
}

#[test]
fn a_token_creature_dying_counts_as_a_death_and_not_as_descending() {
    let mut g = game();
    let me = g.me;
    cast_from_library(&mut g, me, "Test Summon", None);
    let token = *(g.s.battlefield().iter())
        .find(|&&slot| g.s.object(slot).is_token())
        .expect("the Spirit token");
    to_graveyard(&mut g, token, Reason::Destroy);
    assert_eq!(tally(&g, Count::CreaturesDied, me), 1);
    assert_eq!(tally(&g, Count::Descended, me), 0);
}

#[test]
fn a_permanent_card_put_into_a_graveyard_from_anywhere_is_a_descent() {
    let mut g = game();
    let me = g.me;
    // Milled: a creature card and a land card are permanent cards; a sorcery card is not.
    for (name, descended) in [("Test Bear", 1), ("Test Land", 2), ("Test Salve", 2)] {
        let slot = g.give(me, name, Zone::Library);
        to_graveyard(&mut g, slot, Reason::Mill);
        assert_eq!(tally(&g, Count::Descended, me), descended, "{name}");
    }
    // Dying from the battlefield: a death and a descent.
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    to_graveyard(&mut g, bear, Reason::Destroy);
    assert_eq!(tally(&g, Count::Descended, me), 3);
    assert_eq!(tally(&g, Count::CreaturesDied, me), 1);
    assert_eq!(tally(&g, Count::Descended, g.them), 0);
}

#[test]
fn a_stolen_creature_dies_for_its_controller_and_descends_for_its_owner() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(them, "Test Bear", Zone::Battlefield);
    cast_from_library(&mut g, me, "Test Steal", Some(Opt::Object(bear)));
    assert_eq!(g.s.controller(bear), me);
    // Stealing their permanent was a crime.
    assert_eq!(tally(&g, Count::Crimes, me), 1);
    to_graveyard(&mut g, bear, Reason::Destroy);
    assert_eq!(tally(&g, Count::CreaturesDied, me), 1);
    assert_eq!(tally(&g, Count::CreaturesDied, them), 0);
    assert_eq!(tally(&g, Count::Descended, them), 1);
    assert_eq!(tally(&g, Count::Descended, me), 0);
}

#[test]
fn a_spell_that_targets_an_opponent_is_a_crime() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    cast_from_library(&mut g, me, "Test Bolt", Some(Opt::Player(them)));
    assert_eq!(tally(&g, Count::Crimes, me), 1);
    cast_from_library(&mut g, me, "Test Bolt", Some(Opt::Player(me)));
    assert_eq!(tally(&g, Count::Crimes, me), 1);
    assert_eq!(tally(&g, Count::Crimes, them), 0);
}

/// "Draw cards equal to the amount of life you gained this turn."
static RECOUNT: CardDef = sorcery!(
    "Test Recount",
    Effect::Draw {
        player: Players::You,
        count: Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
    }
);
/// "If you gained 3 or more life this turn, draw a card."
static THREE_GAINED: CardDef = sorcery!(
    "Test Three Gained",
    if_then(you_gained_life_at_least(3), &draw(you(), 1))
);
/// "If you gained life this turn, draw a card."
static ANY_GAINED: CardDef = sorcery!(
    "Test Any Gained",
    if_then(you_gained_life_at_least(1), &draw(you(), 1))
);
/// "If you descended this turn, draw a card."
static DESCENT: CardDef = sorcery!("Test Descent", if_then(you_descended(), &draw(you(), 1)));
/// "If no spells were cast last turn, draw a card."
static QUIET: CardDef = sorcery!(
    "Test Quiet",
    if_then(no_spells_last_turn(), &draw(you(), 1))
);
/// "If a player cast two or more spells last turn, draw a card."
static BUSY: CardDef = sorcery!(
    "Test Busy",
    if_then(a_player_cast_at_least_last_turn(2), &draw(you(), 1))
);

/// "As long as you've committed a crime this turn, this creature gets +2/+0", as Omenport
/// Vigilante says it.
static VIGILANTE: CardDef = CardDef {
    name: "Test Vigilante",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Tally(Players::You, Tally::Crimes, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 0)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "This creature gets +X/+0, where X is the life you've lost this turn", as Greven, Predator
/// Captain says it.
static GREVEN: CardDef = CardDef {
    name: "Test Greven",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn),
                &Amount::Fixed(0),
            )],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// Cards that read four tallies of this turn: life gained, descended, crimes and life lost.
/// With the spells of last turn they would need six places, more than `Small` keeps, and the
/// harness's game, which stays in `Small`, would stall.
static READERS: CardTable = CardTable::new(&[
    &LAND,
    &SALVE,
    &MEND,
    &NOTHING,
    &BLEED,
    &BEAR,
    &BOLT,
    &RECOUNT,
    &THREE_GAINED,
    &DESCENT,
    &VIGILANTE,
    &GREVEN,
]);

const READERS_DECK: &Decklist = &[
    (12, "Test Land"),
    (4, "Test Salve"),
    (4, "Test Mend"),
    (2, "Test Nothing"),
    (2, "Test Bleed"),
    (4, "Test Bear"),
    (4, "Test Bolt"),
    (2, "Test Recount"),
    (4, "Test Three Gained"),
    (4, "Test Descent"),
    (2, "Test Vigilante"),
    (2, "Test Greven"),
];

/// A game whose cards read tallies of this turn through `Amount::Tally`.
fn readers() -> Game {
    Game::with(&READERS, READERS_DECK, Profile::EXACT)
}

/// Cards that read the spells cast last turn.
static LAST_TURN: CardTable = CardTable::new(&[&LAND, &NOTHING, &QUIET, &BUSY]);

const LAST_TURN_DECK: &Decklist = &[
    (20, "Test Land"),
    (8, "Test Nothing"),
    (6, "Test Quiet"),
    (6, "Test Busy"),
];

/// Begins the next turn and makes it `player`'s main phase.
fn next_turn(g: &mut Game, player: Seat) {
    g.s.begin_turn(&g.t).unwrap();
    g.main(player);
}

fn hand(g: &Game, player: Seat) -> u32 {
    g.s.hand_size(player)
}

#[test]
fn the_cards_that_read_a_tally_give_it_a_place() {
    let g = readers();
    // Life lost keeps the place of its own index, as it did before places; each other count
    // read takes the lowest place left.
    assert_eq!(g.t.tally_place(Count::LifeLost, Span::ThisTurn), Some(4));
    assert_eq!(g.t.tally_place(Count::LifeGained, Span::ThisTurn), Some(0));
    assert_eq!(g.t.tally_place(Count::Descended, Span::ThisTurn), Some(1));
    assert_eq!(g.t.tally_place(Count::Crimes, Span::ThisTurn), Some(2));
    // Nothing reads life gained of last turn, or the creatures that died.
    assert_eq!(g.t.tally_place(Count::LifeGained, Span::LastTurn), None);
    assert_eq!(g.t.tally_place(Count::CreaturesDied, Span::ThisTurn), None);
    // A static ability reads tallies, so a change in one marks the layer results stale.
    assert!(g.t.tallies().in_layers());
    // Reading the spells of last turn reads this turn's too, kept at the place of its index.
    let last = Game::with(&LAST_TURN, LAST_TURN_DECK, Profile::EXACT);
    assert_eq!(
        last.t.tally_place(Count::SpellsCast, Span::ThisTurn),
        Some(0)
    );
    assert_eq!(
        last.t.tally_place(Count::SpellsCast, Span::LastTurn),
        Some(1)
    );
    assert_eq!(last.t.last_turn_pairs(), &[(0, 1)]);
    assert!(!last.t.tallies().in_layers());
}

#[test]
fn whether_life_was_gained_at_all_needs_no_place() {
    static ONLY_ANY: CardTable = CardTable::new(&[&LAND, &SALVE, &ANY_GAINED]);
    const DECK: &Decklist = &[
        (20, "Test Land"),
        (10, "Test Salve"),
        (10, "Test Any Gained"),
    ];
    let mut g = Game::with(&ONLY_ANY, DECK, Profile::EXACT);
    assert_eq!(g.t.tally_place(Count::LifeGained, Span::ThisTurn), None);
    assert!(!g.t.tallies().in_layers());
    let me = g.me;
    cast_from_library(&mut g, me, "Test Any Gained", None);
    let before = hand(&g, me);
    cast_from_library(&mut g, me, "Test Salve", None);
    cast_from_library(&mut g, me, "Test Any Gained", None);
    assert_eq!(hand(&g, me), before + 1);
}

#[test]
fn the_life_gained_this_turn_is_an_amount_and_a_condition() {
    let mut g = readers();
    let me = g.me;
    // Two, then a loss of five, then one more: three gained, whatever was lost.
    cast_from_library(&mut g, me, "Test Salve", None);
    let before = hand(&g, me);
    cast_from_library(&mut g, me, "Test Three Gained", None);
    assert_eq!(hand(&g, me), before, "two is not three or more");
    cast_from_library(&mut g, me, "Test Bleed", None);
    cast_from_library(&mut g, me, "Test Mend", None);
    cast_from_library(&mut g, me, "Test Three Gained", None);
    assert_eq!(hand(&g, me), before + 1);
    cast_from_library(&mut g, me, "Test Recount", None);
    assert_eq!(hand(&g, me), before + 4);
    // A new turn begins with none gained.
    next_turn(&mut g, me);
    cast_from_library(&mut g, me, "Test Three Gained", None);
    assert_eq!(hand(&g, me), before + 4);
}

#[test]
fn descending_is_a_permanent_card_put_into_your_graveyard() {
    let mut g = readers();
    let (me, them) = (g.me, g.them);
    let before = hand(&g, me);
    cast_from_library(&mut g, me, "Test Descent", None);
    assert_eq!(
        hand(&g, me),
        before,
        "a sorcery card is not a permanent card"
    );
    let theirs = g.give(them, "Test Bear", Zone::Library);
    to_graveyard(&mut g, theirs, Reason::Mill);
    cast_from_library(&mut g, me, "Test Descent", None);
    assert_eq!(hand(&g, me), before, "the opponent descended, not you");
    let land = g.give(me, "Test Land", Zone::Library);
    to_graveyard(&mut g, land, Reason::Mill);
    cast_from_library(&mut g, me, "Test Descent", None);
    assert_eq!(hand(&g, me), before + 1);
}

#[test]
fn last_turns_spells_are_the_turn_befores_whoevers_it_was() {
    let mut g = Game::with(&LAST_TURN, LAST_TURN_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    // A turn with no spells, then one in which "no spells were cast last turn" holds.
    next_turn(&mut g, me);
    let before = hand(&g, me);
    cast_from_library(&mut g, me, "Test Quiet", None);
    assert_eq!(hand(&g, me), before + 1);
    // That turn had one spell: neither holds the next turn.
    next_turn(&mut g, me);
    cast_from_library(&mut g, me, "Test Quiet", None);
    cast_from_library(&mut g, me, "Test Busy", None);
    assert_eq!(hand(&g, me), before + 1);
    // That turn I cast two: a player cast two or more spells last turn.
    next_turn(&mut g, me);
    cast_from_library(&mut g, me, "Test Busy", None);
    assert_eq!(hand(&g, me), before + 2);
    // One spell of mine and one of the opponent's are no player's two.
    g.main(them);
    cast_from_library(&mut g, them, "Test Nothing", None);
    next_turn(&mut g, me);
    cast_from_library(&mut g, me, "Test Busy", None);
    assert_eq!(hand(&g, me), before + 2);
    // The opponent's two spells count as well.
    g.main(them);
    cast_from_library(&mut g, them, "Test Nothing", None);
    cast_from_library(&mut g, them, "Test Nothing", None);
    next_turn(&mut g, me);
    cast_from_library(&mut g, me, "Test Busy", None);
    assert_eq!(hand(&g, me), before + 3);
}

#[test]
fn a_static_ability_reads_this_turns_tallies_as_they_change() {
    let mut g = readers();
    let (me, them) = (g.me, g.them);
    let vigilante = g.give(me, "Test Vigilante", Zone::Battlefield);
    let greven = g.give(me, "Test Greven", Zone::Battlefield);
    g.current();
    assert_eq!(g.s.power(&g.t, vigilante), 1);
    assert_eq!(g.s.power(&g.t, greven), 1);
    cast_from_library(&mut g, me, "Test Bolt", Some(Opt::Player(them)));
    cast_from_library(&mut g, me, "Test Bleed", None);
    g.current();
    assert_eq!(g.s.power(&g.t, vigilante), 3, "a crime this turn");
    assert_eq!(g.s.power(&g.t, greven), 6, "five life lost this turn");
    // A new turn forgets them.
    next_turn(&mut g, me);
    g.current();
    assert_eq!(g.s.power(&g.t, vigilante), 1);
    assert_eq!(g.s.power(&g.t, greven), 1);
}

/// "Destroy all creatures."
static WIPE: CardDef = sorcery!(
    "Test Wipe",
    vellum_card::effect::build::destroy(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Types(Types::CREATURE),
    })
);

/// "If a permanent left the battlefield under your control this turn, draw a card."
static REVOLT_DRAW: CardDef = sorcery!(
    "Test Revolt Draw",
    if_then(
        Condition::PermanentLeftBattlefield(Players::You),
        &draw(you(), 1)
    )
);

/// An artifact whose static ability grants +2/+0 to your creatures as long as a creature died
/// this turn, keeping `Tallies::in_layers()` on even while creatures die in a single batch.
static MORBID_BANNER: CardDef = CardDef {
    name: "Test Morbid Banner",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: Some(Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 0)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static WIPE_CARDS: CardTable =
    CardTable::new(&[&LAND, &BEAR, &WIPE, &REVOLT_DRAW, &DESCENT, &MORBID_BANNER]);

const WIPE_DECK: &Decklist = &[
    (20, "Test Land"),
    (8, "Test Bear"),
    (4, "Test Wipe"),
    (4, "Test Revolt Draw"),
    (2, "Test Descent"),
    (2, "Test Morbid Banner"),
];

/// Destroying multiple creatures in one batch while `LeftBattlefield`, `CreaturesDied`,
/// `Descended` and a layer-reading tally static ability are all active must read pre-move
/// types and controllers before any tally write marks `derived_dirty`.
#[test]
fn multi_creature_wipe_with_layer_tally_and_revolt_counts_every_death() {
    let mut g = Game::with(&WIPE_CARDS, WIPE_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    assert!(g.t.tallies().in_layers());
    g.give(me, "Test Morbid Banner", Zone::Battlefield);
    g.give(me, "Test Bear", Zone::Battlefield);
    g.give(me, "Test Bear", Zone::Battlefield);
    g.give(them, "Test Bear", Zone::Battlefield);
    g.current();

    cast_from_library(&mut g, me, "Test Wipe", None);
    assert_eq!(tally(&g, Count::CreaturesDied, me), 2);
    assert_eq!(tally(&g, Count::CreaturesDied, them), 1);
    assert_eq!(tally(&g, Count::Descended, me), 2);
    assert_eq!(tally(&g, Count::Descended, them), 1);
    // Revolt holds and the morbid banner pumps a new creature entering this turn.
    let before = hand(&g, me);
    cast_from_library(&mut g, me, "Test Revolt Draw", None);
    assert_eq!(hand(&g, me), before + 1);
    let survivor = g.give(me, "Test Bear", Zone::Battlefield);
    g.current();
    assert_eq!(g.s.power(&g.t, survivor), 4);
}

/// Gaining more than 255 life in `Small` when `Capability::LifeGainRules` is active (flag only)
/// and no card reads the `LifeGained` count must not spuriously return `Full`.
#[test]
fn large_life_gain_with_flag_only_does_not_overflow_small_count() {
    static ONLY_ANY: CardTable = CardTable::new(&[&LAND, &SALVE, &ANY_GAINED]);
    const DECK: &Decklist = &[
        (20, "Test Land"),
        (10, "Test Salve"),
        (10, "Test Any Gained"),
    ];
    let mut g = Game::with(&ONLY_ANY, DECK, Profile::EXACT);
    let me = g.me;
    assert_eq!(g.t.tally_place(Count::LifeGained, Span::ThisTurn), None);
    let before = g.s.player(me).life();
    let mut game = vellum_rules::Game::new(&mut g.s, &g.t, &mut g.x.events);
    vellum_rules::game::life::gain(&mut game, me, 300).expect("flag-only gain fits Small");
    assert_eq!(g.s.player(me).life(), before + 300);
    let before_hand = hand(&g, me);
    cast_from_library(&mut g, me, "Test Any Gained", None);
    assert_eq!(hand(&g, me), before_hand + 1);
}

#[test]
fn a_sacrifice_counts_for_the_player_who_controlled_the_permanent() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.t.read_tallies(&[(Count::PermanentsSacrificed, Span::ThisTurn)]);
    let (me, them) = (g.me, g.them);
    let bear = g.give(them, "Test Bear", Zone::Battlefield);
    cast_from_library(&mut g, me, "Test Steal", Some(Opt::Object(bear)));
    to_graveyard(&mut g, bear, Reason::Sacrifice);
    // A token and a land count as well, and neither a destroyed creature nor a milled card does.
    cast_from_library(&mut g, me, "Test Summon", None);
    let token = *(g.s.battlefield().iter())
        .find(|&&slot| g.s.object(slot).is_token())
        .expect("the Spirit token");
    to_graveyard(&mut g, token, Reason::Sacrifice);
    let land = g.give(me, "Test Land", Zone::Battlefield);
    to_graveyard(&mut g, land, Reason::Sacrifice);
    let destroyed = g.give(me, "Test Bear", Zone::Battlefield);
    to_graveyard(&mut g, destroyed, Reason::Destroy);
    let milled = g.give(me, "Test Bear", Zone::Library);
    to_graveyard(&mut g, milled, Reason::Mill);
    assert_eq!(tally(&g, Count::PermanentsSacrificed, me), 3);
    assert_eq!(tally(&g, Count::PermanentsSacrificed, them), 0);
    // The turn clears it.
    g.s.begin_turn(&g.t).unwrap();
    assert_eq!(tally(&g, Count::PermanentsSacrificed, me), 0);
}

/// "If a nonland permanent left the battlefield this turn or a spell was warped this turn,
/// draw a card."
static VOID_DRAW: CardDef = sorcery!("Test Void Draw", if_then(Condition::VOID, &draw(you(), 1)));

/// A land that is a creature too, as a land an effect animates is.
static GROVE: CardDef = CardDef {
    name: "Test Grove",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::LAND.union(Types::CREATURE),
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
};

/// A batch that takes a creature land off the battlefield leaves void off, and one that also
/// takes a creature, whoever controlled it, turns it on for each player until the turn ends.
#[test]
fn void_reads_whether_what_left_was_a_land() {
    static VOID_CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &WIPE, &VOID_DRAW, &GROVE]);
    const DECK: &Decklist = &[
        (20, "Test Land"),
        (6, "Test Bear"),
        (4, "Test Wipe"),
        (6, "Test Void Draw"),
        (4, "Test Grove"),
    ];
    let mut g = Game::with(&VOID_CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let draws = |g: &mut Game| {
        let before = hand(g, me);
        cast_from_library(g, me, "Test Void Draw", None);
        hand(g, me) - before
    };
    g.give(me, "Test Grove", Zone::Battlefield);
    g.give(them, "Test Grove", Zone::Battlefield);
    cast_from_library(&mut g, me, "Test Wipe", None);
    assert_eq!(draws(&mut g), 0, "only lands left");

    g.give(me, "Test Grove", Zone::Battlefield);
    g.give(them, "Test Bear", Zone::Battlefield);
    cast_from_library(&mut g, me, "Test Wipe", None);
    assert_eq!(draws(&mut g), 1, "an opponent's nonland permanent left");
    next_turn(&mut g, me);
    assert_eq!(draws(&mut g), 0, "the turn clears it");
}

const ANY: Filter = Filter::Any;
const DIED: ZoneMoves = ZoneMoves::died(&ANY);
const BURIED: ZoneMoves = ZoneMoves::put_into_graveyard(&ANY, Some(vellum_card::Zone::Battlefield));
const RETURNED: ZoneMoves = ZoneMoves::put_into_hand(&ANY);

const fn moved(moves: ZoneMoves) -> Amount {
    Amount::Tally(Players::You, Tally::ZoneMoves(moves), Span::ThisTurn)
}

/// Reads each kind of move, so that the table keeps them.
static MOVES: CardDef = sorcery!(
    "Test Moves",
    Effect::GainLife {
        player: Players::You,
        amount: Amount::Sum(&moved(DIED), &Amount::Sum(&moved(BURIED), &moved(RETURNED))),
    }
);

static MOVERS: CardTable = CardTable::new(&[&LAND, &BEAR, &STEAL, &MOVES]);

#[test]
fn a_stolen_creature_dies_for_its_controller_and_goes_to_its_owners_zone() {
    const DECK: &Decklist = &[
        (20, "Test Land"),
        (10, "Test Bear"),
        (6, "Test Steal"),
        (4, "Test Moves"),
    ];
    let mut g = Game::with(&MOVERS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let count = |g: &Game, moves, player| {
        g.s.tallied(&g.t, Tally::ZoneMoves(moves), Span::ThisTurn, player)
    };
    for zone in [Zone::Graveyard, Zone::Hand] {
        let bear = g.give(them, "Test Bear", Zone::Battlefield);
        cast_from_library(&mut g, me, "Test Steal", Some(Opt::Object(bear)));
        assert_eq!(g.s.controller(bear), me);
        event::move_batch(
            &mut g.s,
            &g.t,
            &mut g.x.events,
            Bitboard::single(bear),
            zone,
            Reason::Destroy,
            Entry::default(),
        )
        .unwrap();
    }
    assert_eq!((count(&g, DIED, me), count(&g, DIED, them)), (1, 0));
    assert_eq!((count(&g, BURIED, me), count(&g, BURIED, them)), (0, 1));
    assert_eq!((count(&g, RETURNED, me), count(&g, RETURNED, them)), (0, 1));
}
