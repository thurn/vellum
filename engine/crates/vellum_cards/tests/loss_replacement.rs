//! Both `XMage` and Forge apply the loss before destroying lethally damaged creatures.
//! Neither offers the choice of destination in the 2017-02-09 Exquisite Archangel ruling, or in the
//! 2008-10-01 Lich's Mirror ruling, and neither ends the loop that another of its rulings describes.

use vellum_cards::{CARDS, names};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{
    Counters, Pick, Slots,
    prelude::{ME, P0, P1, P2, Resolve, Scenario, THEM},
};
use vellum_scenario_types::{Player, ends_in_draw, stack, wins};

const ANGEL: &str = names::EXQUISITE_ARCHANGEL;
const MIRROR: &str = names::LICHS_MIRROR;
const THRONE: &str = names::THE_GOLDEN_THRONE;
const BEARS: &str = names::GRIZZLY_BEARS;

fn check(scenario: &Scenario) {
    for slots in Slots::ALL {
        vellum_scenario::trace_with(&CARDS, scenario, slots).unwrap();
    }
    vellum_scenario::plays_alike_in_both_layouts(&CARDS, scenario).unwrap();
    vellum_scenario::plays_alike_with_batches(&CARDS, scenario).unwrap();
}

/// CR 704.3 says to perform the actions "simultaneously as a single event".
/// Neither creature is still present to see the subsequent life gain.
#[test]
fn the_dying_epicure_does_not_trigger_when_its_controller_is_saved() {
    const GAME: Scenario =
        Scenario::new("a creature dying beside the Angel does not see the life gain")
            .interaction(&[names::INFERNO, names::EPICURE_OF_BLOOD])
            .life(P1, 5)
            .battlefield(P1, &[ANGEL, names::EPICURE_OF_BLOOD])
            .battlefield(P0, &[names::MOUNTAIN; 7])
            .hand(P0, &[names::INFERNO])
            .actions(&[
                ME.casts(names::INFERNO),
                Resolve,
                THEM.picks(ANGEL),
                THEM.life(20),
                THEM.has(Zone::Exile, ANGEL, 1),
                THEM.has(Zone::Graveyard, names::EPICURE_OF_BLOOD, 1),
                ME.life(14),
                stack(0),
            ]);
    check(&GAME);
}

/// The ruling says "You choose whether Exquisite Archangel is moved to exile
/// or to your graveyard." Both destinations still give the player life.
#[test]
fn the_angel_can_die_instead_of_going_to_exile() {
    const GAME: Scenario = Scenario::new(
        "a mortally wounded Angel can go to the graveyard and still save its controller",
    )
    .interaction(&[names::INFERNO])
    .life(P1, 5)
    .battlefield(P1, &[ANGEL])
    .battlefield(P0, &[names::MOUNTAIN; 7])
    .hand(P0, &[names::INFERNO])
    .actions(&[
        ME.casts(names::INFERNO),
        Resolve,
        THEM.answers(DecisionKind::ChooseObject, Pick::Done),
        THEM.life(20),
        THEM.has(Zone::Graveyard, ANGEL, 1),
        ME.life(14),
    ]);
    check(&GAME);
}

/// You control Lich's Mirror and a creature that Inferno kills as it takes your last life. The
/// opponent keeps a second spell to cast, so the game stops before your next draw.
const fn inferno(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[names::INFERNO, names::LIGHTNING_BOLT])
        .life(P1, 3)
        .battlefield(P1, &[MIRROR, BEARS])
        .graveyard(P1, &[names::HILL_GIANT])
        .library(P1, &[names::ISLAND; 10])
        .battlefield(P0, &[names::MOUNTAIN; 8])
        .hand(P0, &[names::INFERNO, names::LIGHTNING_BOLT])
}

/// The check would put the creature into the graveyard and shuffle it away "simultaneously as a
/// single event" (CR 704.3). The ruling says "The creature's controller chooses which one."
#[test]
fn a_creature_dying_with_the_loss_can_be_shuffled_away_by_the_mirror() {
    const GAME: Scenario = inferno("a creature dying with your loss is shuffled away").actions(&[
        ME.casts(names::INFERNO),
        Resolve,
        THEM.picks(BEARS),
        THEM.life(20),
        THEM.has_cards(Zone::Graveyard, 0),
        THEM.has_cards(Zone::Library, 6),
    ]);
    check(&GAME);
}

/// "If the creature is put into your graveyard, it isn't shuffled into your library", though the
/// cards that were there before it are.
#[test]
fn a_creature_dying_with_the_loss_can_stay_in_the_graveyard() {
    const GAME: Scenario = inferno("a creature dying with your loss stays in the graveyard")
        .actions(&[
            ME.casts(names::INFERNO),
            Resolve,
            THEM.answers(DecisionKind::ChooseObject, Pick::Done),
            THEM.life(20),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has_cards(Zone::Graveyard, 1),
            THEM.has_cards(Zone::Library, 5),
        ]);
    check(&GAME);
}

/// The ruling on a Mirror that its controller does not own says "An involuntary infinite loop will
/// be created, and the game will end in a draw" (CR 104.4b).
#[test]
fn a_borrowed_mirror_and_ten_poison_counters_make_the_game_a_draw() {
    const NINE_POISON: &[Counters] = &[Counters {
        kind: CounterKind::Poison,
        count: 9,
    }];
    const GAME: Scenario = Scenario::new("ten poison counters and a borrowed Mirror are a draw")
        .interaction(&[names::HARMLESS_OFFERING, names::PROLOGUE_TO_PHYRESIS])
        .player_counters(P1, NINE_POISON)
        .library(P1, &[names::ISLAND; 12])
        .battlefield(
            P0,
            &[
                MIRROR,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::HARMLESS_OFFERING, names::PROLOGUE_TO_PHYRESIS])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(names::HARMLESS_OFFERING),
            ME.targets(MIRROR),
            Resolve,
            THEM.controls(MIRROR, 1),
            ME.casts(names::PROLOGUE_TO_PHYRESIS),
            Resolve,
            ends_in_draw(),
        ]);
    check(&GAME);
}

/// Each source says what its own controller's life total becomes. The Throne makes it 1 and the
/// Archangel the starting life total, though one spell would have both players lose at once.
#[test]
fn two_players_saved_at_once_each_get_the_life_total_their_own_source_says() {
    const GAME: Scenario = Scenario::new("two opponents lose at once, one with the Throne")
        .seats(3)
        .interaction(&[names::FLAME_RIFT])
        .life(P1, 3)
        .life(P2, 3)
        .battlefield(P0, &[names::MOUNTAIN; 2])
        .battlefield(P1, &[THRONE])
        .battlefield(P2, &[ANGEL])
        .hand(P0, &[names::FLAME_RIFT])
        .actions(&[
            ME.casts(names::FLAME_RIFT),
            Resolve,
            THEM.life(1),
            THEM.has(Zone::Exile, THRONE, 1),
            Player(P2).life(20),
            Player(P2).has(Zone::Exile, ANGEL, 1),
        ]);
    check(&GAME);
}

/// The ruling says "your life total becomes 1, but you will lose the game immediately afterward
/// because you still have ten or more poison counters."
#[test]
fn the_throne_does_not_save_a_player_with_ten_poison_counters() {
    const NINE_POISON: &[Counters] = &[Counters {
        kind: CounterKind::Poison,
        count: 9,
    }];
    const GAME: Scenario = Scenario::new("ten poison counters still lose after the Throne")
        .interaction(&[names::PROLOGUE_TO_PHYRESIS])
        .player_counters(P1, NINE_POISON)
        .battlefield(P0, &[names::ISLAND; 2])
        .battlefield(P1, &[THRONE])
        .hand(P0, &[names::PROLOGUE_TO_PHYRESIS])
        .actions(&[ME.casts(names::PROLOGUE_TO_PHYRESIS), Resolve, wins(ME)]);
    check(&GAME);
}

/// The controller of a stolen Throne is the one it saves, and it goes to its owner's exile.
#[test]
fn a_borrowed_throne_saves_the_player_who_controls_it() {
    const GAME: Scenario = Scenario::new("a borrowed Throne saves its controller")
        .interaction(&[names::HARMLESS_OFFERING, names::LIGHTNING_BOLT])
        .life(P1, 3)
        .battlefield(
            P0,
            &[
                THRONE,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::HARMLESS_OFFERING, names::LIGHTNING_BOLT])
        .actions(&[
            ME.casts(names::HARMLESS_OFFERING),
            ME.targets(THRONE),
            Resolve,
            THEM.controls(THRONE, 1),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(1),
            ME.has(Zone::Exile, THRONE, 1),
        ]);
    check(&GAME);
}
