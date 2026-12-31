//! A scenario's starting position (architecture §17.1): every card starts in its owner's
//! library, in slots numbered as [`Slots`] says, and moves to its zone.

mod ante;
mod attractions;
mod large;
mod layout;

pub use layout::with_layout;
pub(crate) use layout::with_shared_layout;

use vellum_engine::card::{CardShape, Colors, FaceIx};
use vellum_engine::rng::SplitMix64;
use vellum_engine::state::LinkKind;
use vellum_engine::state::{CounterKind, Memo, Tracker};
use vellum_engine::table::{Capability, TableError};
use vellum_engine::{
    CardId, CardTable, Choice, DecisionKind, Format, GameTable, Layout, Opt, Profile, Replay,
    Scratch, Seat, State, Step, Zone, apply, next,
};
use vellum_scenario_types::{FILLER_LIBRARY, GameFormat, PlayerSetup};

use crate::{Failure, Scenario};

/// How a scenario's setup numbers each deck's slots. Slot numbers are public handles that
/// say nothing about a card (architecture §13), so a scenario must play out the same under
/// every numbering: a rule that reads one is an engine bug (docs/bugs.md has several).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Slots {
    /// As [`State::new`] deals them.
    #[default]
    Dealt,
    /// Last first.
    Reversed,
    /// Shuffled, by a fixed seed.
    Shuffled,
}

impl Slots {
    pub const ALL: [Slots; 3] = [Slots::Dealt, Slots::Reversed, Slots::Shuffled];

    /// Renumbers the deck slots of a game that has yet to begin.
    fn apply<L: Layout>(self, s: &mut State<L>) {
        match self {
            Slots::Dealt => {}
            Slots::Reversed => s.board().reverse_deck_slots(),
            Slots::Shuffled => {
                let mut rng = SplitMix64::new(0x510f_5eed);
                s.board().renumber_deck_slots(|slots| rng.shuffle(slots));
            }
        }
    }
}

/// A scenario's starting position and the table it is played on, for tests that drive the
/// engine themselves from a hand-built position, such as the agents'. Its actions are not
/// run. A setup that Small can't hold, such as one played for ante, is refused:
/// [`position_in`] gives it in Large.
pub fn position(
    cards: &'static CardTable,
    scenario: &Scenario,
) -> Result<(GameTable, State), Failure> {
    position_in(cards, scenario)
}

/// [`position`] in layout `L`.
pub fn position_in<L: Layout>(
    cards: &'static CardTable,
    scenario: &Scenario,
) -> Result<(GameTable, State<L>), Failure> {
    setup(cards, scenario, Slots::Dealt)
}

/// A scenario's starting position as [`position`] gives it, with its slots numbered as
/// `slots` says.
pub(crate) fn setup<L: Layout>(
    cards: &'static CardTable,
    scenario: &Scenario,
    slots: Slots,
) -> Result<(GameTable, State<L>), Failure> {
    let t = table(cards, scenario)?;
    let s = State::deal(&t, scenario.setup.seed, Profile::EXACT)
        .map_err(|error| setup_failure(scenario, error.to_string()))?;
    let s = arrange(&t, s, scenario, slots)?;
    Ok((t, s))
}

/// Like [`setup`], in layout `L` and returning a shared [`GameTable`] cached per thread for identical constructed
/// decklists so repeated scenarios of one card do not rebuild the same table.
pub(crate) fn setup_shared<L: Layout>(
    cards: &'static CardTable,
    scenario: &Scenario,
    slots: Slots,
) -> Result<(std::sync::Arc<GameTable>, State<L>), Failure> {
    let t = table_shared(cards, scenario)?;
    let s = State::deal(&t, scenario.setup.seed, Profile::EXACT)
        .map_err(|error| setup_failure(scenario, error.to_string()))?;
    let s = arrange(&t, s, scenario, slots)?;
    Ok((t, s))
}

fn setup_failure(scenario: &Scenario, message: String) -> Failure {
    Failure {
        scenario: scenario.name,
        action: None,
        message,
    }
}

type TableCacheKey = (
    usize,
    bool,
    bool,
    Vec<Vec<(u8, &'static str)>>,
    Vec<Vec<(u8, &'static str)>>,
    Vec<Vec<vellum_card::AttractionPrint>>,
);

thread_local! {
    static TABLE_CACHE: std::cell::RefCell<Vec<(TableCacheKey, std::sync::Arc<GameTable>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn table_shared(
    cards: &'static CardTable,
    scenario: &Scenario,
) -> Result<std::sync::Arc<GameTable>, Failure> {
    let noted = |p: &PlayerSetup| !p.draft_notes.is_empty() || !p.supplement.sheets.is_empty();
    if scenario.setup.shared.is_some()
        || scenario.setup.format == GameFormat::Commander
        || scenario.setup.players().iter().any(noted)
    {
        return table(cards, scenario).map(std::sync::Arc::new);
    }
    let players = scenario.setup.players();
    if players.iter().any(|p| {
        p.commanders.iter().any(Option::is_some)
            || !p.command.is_empty()
            || p.commander_color != Colors::NONE
            || p.commander_casts > 0
            || p.commander_damage.iter().any(|&n| n > 0)
    }) {
        return Err(setup_failure(
            scenario,
            "only a Commander setup has commanders or a command zone".to_owned(),
        ));
    }
    let decks = decks(cards, scenario);
    let sideboards: Vec<Vec<(u8, &'static str)>> = players
        .iter()
        .map(|p| p.sideboard.iter().map(|&name| (1, name)).collect())
        .collect();
    let counters = players.iter().any(|p| !p.counters.is_empty());
    let key = (
        std::ptr::from_ref(cards) as usize,
        counters,
        scenario.setup.plays_for_ante(),
        decks,
        sideboards,
        attractions::decks(cards, players),
    );
    if let Some(found) = TABLE_CACHE.with(|cell| {
        let mut cache = cell.borrow_mut();
        if let Some(pos) = cache.iter().position(|(k, _)| *k == key) {
            let entry = cache.remove(pos);
            let arc = std::sync::Arc::clone(&entry.1);
            cache.push(entry);
            Some(arc)
        } else {
            None
        }
    }) {
        return Ok(found);
    }
    let deck_slices: Vec<&[(u8, &str)]> = key.3.iter().map(Vec::as_slice).collect();
    let side_slices: Vec<&[(u8, &str)]> = key.4.iter().map(Vec::as_slice).collect();
    let mut built = GameTable::with_supplements(
        Format::constructed(),
        cards,
        &deck_slices,
        &[],
        &side_slices,
        &[],
        &attractions::supplements(&key.5),
    )
    .map_err(|error| setup_failure(scenario, format!("{error:?}")))?;
    if counters {
        built.enable_starting_player_counters();
    }
    ante::play_for(&mut built, &scenario.setup);
    let arc = std::sync::Arc::new(built);
    TABLE_CACHE.with(|cell| {
        let mut cache = cell.borrow_mut();
        if cache.len() >= 16 {
            cache.remove(0);
        }
        cache.push((key, std::sync::Arc::clone(&arc)));
    });
    Ok(arc)
}

fn table(cards: &'static CardTable, scenario: &Scenario) -> Result<GameTable, Failure> {
    let mut built = table_of_cards(cards, scenario)?;
    for (seat, player) in Seat::ALL.into_iter().zip(scenario.setup.players()) {
        built
            .note_draft(seat, player.draft_notes, cards)
            .map_err(|error| match error {
                TableError::UnknownCard(name) => setup_failure(
                    scenario,
                    format!("no card removed from the draft is {name}"),
                ),
                other => setup_failure(scenario, format!("{other:?}")),
            })?;
        built.register_sheets(seat, player.supplement.sheets);
    }
    Ok(built)
}

fn table_of_cards(cards: &'static CardTable, scenario: &Scenario) -> Result<GameTable, Failure> {
    let players = scenario.setup.players();
    let fail = |message: &str| Err(setup_failure(scenario, message.to_owned()));
    let commander = scenario.setup.format == GameFormat::Commander;
    if !commander
        && players.iter().any(|p| {
            p.commanders.iter().any(Option::is_some)
                || !p.command.is_empty()
                || p.commander_color != Colors::NONE
                || p.commander_casts > 0
                || p.commander_damage.iter().any(|&n| n > 0)
        })
    {
        return fail("only a Commander setup has commanders or a command zone");
    }
    let sideboards: Vec<Vec<(u8, &'static str)>> = players
        .iter()
        .map(|p| p.sideboard.iter().map(|&name| (1, name)).collect())
        .collect();
    let sideboards: Vec<&[(u8, &str)]> = sideboards.iter().map(Vec::as_slice).collect();
    let table_failure = |error| setup_failure(scenario, format!("{error:?}"));
    let mut table = if let Some(shared) = scenario.setup.shared {
        for p in players {
            if !p.graveyard.is_empty() || p.library != FILLER_LIBRARY {
                return fail("a shared setup leaves each player's library and graveyard unset");
            }
        }
        let shared_deck: Vec<(u8, &str)> = players
            .iter()
            .flat_map(player_owned_cards)
            .chain(shared.library.iter().copied())
            .chain(shared.graveyard.iter().copied())
            .map(|name| (1, name))
            .collect();
        let mut decks = vec![shared_deck];
        decks.resize_with(players.len(), Vec::new);
        let decks: Vec<&[(u8, &str)]> = decks.iter().map(Vec::as_slice).collect();
        GameTable::for_seats(Format::shared_deck(), cards, &decks, &sideboards)
            .map_err(table_failure)?
    } else if commander {
        commander_table(cards, scenario)?
    } else {
        let decks = decks(cards, scenario);
        let decks: Vec<&[(u8, &str)]> = decks.iter().map(Vec::as_slice).collect();
        let given = attractions::decks(cards, players);
        let supplements = attractions::supplements(&given);
        let format = Format::constructed();
        GameTable::with_supplements(format, cards, &decks, &[], &sideboards, &[], &supplements)
            .map_err(table_failure)?
    };
    if players.iter().any(|p| !p.counters.is_empty()) {
        table.enable_starting_player_counters();
    }
    ante::play_for(&mut table, &scenario.setup);
    Ok(table)
}

/// The table of a Commander setup: each seat's library is every card the setup names for it
/// but its commanders, which lead the deck from outside it (CR 903.3).
///
/// A commander the setup names in another zone is dealt into the command zone like any
/// other, and `arrange` moves it from there.
fn commander_table(cards: &'static CardTable, scenario: &Scenario) -> Result<GameTable, Failure> {
    let fail = |message: String| Err(setup_failure(scenario, message));
    let mut decks = Vec::new();
    let mut commanders = Vec::new();
    let mut companions = Vec::new();
    for (seat, p) in scenario.setup.seated() {
        let seat = seat.get();
        let leaders = p.commander_cards();
        if leaders.is_empty() {
            return fail(format!(
                "P{seat} has no commander: give `.command_zone(P{seat}, &[card])`"
            ));
        }
        let mut names = attractions::library_cards(cards, p);
        for &commander in leaders.iter().filter(|card| !p.command.contains(card)) {
            // The commander the setup puts in another zone is the commander's own card, so the
            // deck holds no other card of that name (CR 903.5b: a Commander deck is singleton).
            let Some(at) = names.iter().position(|&name| name == commander) else {
                return fail(format!(
                    "P{seat}'s commander {commander} is in no zone of the setup"
                ));
            };
            names.remove(at);
            if names.contains(&commander) {
                return fail(format!("P{seat} names its commander {commander} twice"));
            }
        }
        // Only a companion is outside a Commander game (CR 903.5f: no sideboards).
        companions.push(p.sideboard.iter().map(|&n| (1, n)).collect::<Vec<_>>());
        decks.push(names.into_iter().map(|name| (1, name)).collect::<Vec<_>>());
        commanders.push(
            leaders
                .into_iter()
                .map(|name| (1, name))
                .collect::<Vec<_>>(),
        );
    }
    let decks: Vec<&[(u8, &str)]> = decks.iter().map(Vec::as_slice).collect();
    let commanders: Vec<&[(u8, &str)]> = commanders.iter().map(Vec::as_slice).collect();
    let companions: Vec<&[(u8, &str)]> = companions.iter().map(Vec::as_slice).collect();
    let identities: Vec<Colors> = commanders
        .iter()
        .map(|list| {
            // CR 702.124c: "A rule or effect that refers to your commander’s color identity
            // refers to the combined color identities of your two commanders."
            list.iter().fold(Colors::NONE, |all, &(_, name)| {
                all.union(color_identity(name))
            })
        })
        .collect();
    let format = Format::commander();
    let given = attractions::decks(cards, scenario.setup.players());
    GameTable::with_supplements(
        format,
        cards,
        &decks,
        &commanders,
        &companions,
        &identities,
        &attractions::supplements(&given),
    )
    .map_err(|error| setup_failure(scenario, format!("{error:?}")))
}

/// The color identity the card store gives the card `name`, or no colors for a card it lacks,
/// such as a test-only definition (CR 903.4).
fn color_identity(name: &str) -> Colors {
    let Some(record) = vellum_card_store::STORE.card(name) else {
        return Colors::NONE;
    };
    let identity = record.color_identity();
    vellum_card_store::Color::ALL
        .into_iter()
        .zip(Colors::EACH)
        .filter(|&(color, _)| identity.contains(color))
        .fold(Colors::NONE, |all, (_, colors)| all.union(colors))
}

fn player_owned_cards(p: &PlayerSetup) -> impl Iterator<Item = &'static str> + '_ {
    p.hand
        .iter()
        .chain(p.battlefield)
        .chain(p.permanents.iter().filter(|b| !b.token).map(|b| &b.card))
        .chain(p.permanents.iter().flat_map(|b| b.exiled_with))
        .chain(p.exile)
        .chain(p.ante)
        .copied()
}

fn player_cards(p: &PlayerSetup) -> impl Iterator<Item = &'static str> + '_ {
    player_owned_cards(p)
        .chain(p.graveyard.iter().copied())
        .chain(p.library.iter().copied())
}

/// Every card the setup names, by owner: the decks the game is built from. An Attraction is dealt
/// apart from them ([`attractions`]).
fn decks(cards: &'static CardTable, scenario: &Scenario) -> Vec<Vec<(u8, &'static str)>> {
    scenario
        .setup
        .players()
        .iter()
        .map(|p| {
            (attractions::library_cards(cards, p)
                .into_iter()
                .map(|name| (1, name)))
            .collect()
        })
        .collect()
}

/// The setup's position: every card starts in its owner's library and moves to its zone.
fn arrange<L: Layout>(
    t: &GameTable,
    mut s: State<L>,
    scenario: &Scenario,
    slots: Slots,
) -> Result<State<L>, Failure> {
    let setup = &scenario.setup;
    let shared = setup.shared.is_some();
    slots.apply(&mut s);
    s.stack_attraction_decks(t);
    if setup.turn > 0 {
        s.board().begin_at(setup.turn, setup.active, setup.step);
        if t.can(vellum_engine::table::Capability::TurnStructure) {
            s.plan_from_current_step(t).map_err(|_| {
                setup_failure(scenario, "the initial turn plan is full".to_string())
            })?;
        }
    }
    let full = |_| setup_failure(scenario, "a zone is full".to_string());
    for (p, player) in setup.seated() {
        leave_command_zone(&mut s, t, scenario, p, player)?;
        s.board().set_life(p, L::Life::from(player.life));
        set_speed(&mut s, t, scenario, p, player.speed)?;
        give_counters(&mut s, t, scenario, p, player)?;
        for &name in player.hand {
            let slot = library_slot(&s, t, p, name);
            if shared {
                s.claim(slot, p);
            }
            s.board().place(slot, Zone::Hand).map_err(full)?;
        }
        for b in player.all_permanents() {
            place_permanent(&mut s, t, scenario, p, b, shared)?;
        }
        // Top first: the last placed is on top.
        if !shared {
            for &name in player.graveyard.iter().rev() {
                let slot = library_slot(&s, t, p, name);
                s.board().place(slot, Zone::Graveyard).map_err(full)?;
            }
        }
        for (name, zone) in ante::exiled_and_anted(player) {
            let slot = library_slot(&s, t, p, name);
            if shared {
                s.claim(slot, p);
            }
            s.board().place(slot, zone).map_err(full)?;
        }
        if !shared {
            order_library_from(&mut s, t, p, player.library);
        }
        set_commander_history(&mut s, t, scenario, p, player)?;
        if let Some(card) = player.companion {
            let index = s
                .companion_choices(t, p)
                .find(|&(_, c)| t.def(c).name == card)
                .map(|(index, _)| index)
                .ok_or_else(|| {
                    setup_failure(
                        scenario,
                        format!(
                            "{card} is not a companion this deck may reveal: it must be in the \
                             sideboard, and the deck must fulfill its companion condition"
                        ),
                    )
                })?;
            s.reveal_companion(p, index);
        }
    }
    if let Some(shared_setup) = setup.shared {
        // Top first: the last placed is on top.
        for &name in shared_setup.graveyard.iter().rev() {
            let slot = library_slot(&s, t, Seat::P0, name);
            s.board().place(slot, Zone::Graveyard).map_err(full)?;
        }
        order_library_from(&mut s, t, Seat::P0, shared_setup.library);
    }
    ring(&mut s, t, scenario, setup)?;
    if setup.day_night != vellum_card::TimeOfDay::Neither {
        if !t.can(vellum_engine::table::Capability::DayNight) {
            return Err(setup_failure(
                scenario,
                "day or night in a game with no card of day and night".to_owned(),
            ));
        }
        s.set_day_night(t, day_night(setup.day_night));
    }
    if setup.turn == 0 {
        s.board().set_flip_winner(setup.active);
        let mut x = Scratch::new();
        let Step::Decide(d) = next(&mut s, t, &mut x, &mut Replay) else {
            return Err(setup_failure(
                scenario,
                "pregame setup expected PlayOrDraw decision".to_owned(),
            ));
        };
        debug_assert_eq!(d.kind, DecisionKind::PlayOrDraw);
        let play = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c) == Some(Opt::Play))
            .expect("PlayOrDraw offers Play");
        apply(&mut s, t, &mut x, &mut Replay, play);
    }
    attractions::visit(&mut s, t, setup)
        .map_err(|_| setup_failure(scenario, "too many visits".to_owned()))?;
    Ok(s)
}

/// Gives `player` the speed the setup names, which only a game with a card that gives speed
/// (`Capability::Speed`) can hold.
fn set_speed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    scenario: &Scenario,
    player: Seat,
    speed: u8,
) -> Result<(), Failure> {
    if speed != 0 {
        if !t.can(Capability::Speed) {
            return Err(setup_failure(
                scenario,
                "a speed in a game with no card that gives one".to_owned(),
            ));
        }
        s.set_speed(t, player, speed);
    }
    Ok(())
}

/// Gives `player` the counters and the sticker sheets the setup names. Only a game with a card that gives rad counters
/// has their triggered ability (`Capability::Radiation`), so no other can start with one.
fn give_counters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    scenario: &Scenario,
    player: Seat,
    setup: &PlayerSetup,
) -> Result<(), Failure> {
    for counter in setup.counters {
        if counter.kind == CounterKind::Rad && !t.can(Capability::Radiation) {
            return Err(setup_failure(
                scenario,
                "rad counters in a game with no card that gives them".to_owned(),
            ));
        }
        s.add_player_counters(player, counter.kind, L::Count::from(counter.count))
            .map_err(|_| setup_failure(scenario, "starting player counters do not fit".into()))?;
    }
    // A setup before the game has the rules choose among the sheets.
    if scenario.setup.turn > 0 {
        for &sheet in setup.supplement.sheets {
            s.give_sheet(player, sheet)
                .map_err(|_| setup_failure(scenario, "the sticker sheets do not fit".into()))?;
        }
    }
    Ok(())
}

/// A commander the setup names outside the command zone moves out of it, into its owner's
/// library, where the zones `arrange` fills find it by name and place it. It keeps its
/// commander designation, which is the card's (CR 903.3).
fn leave_command_zone<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    scenario: &Scenario,
    p: Seat,
    player: &PlayerSetup,
) -> Result<(), Failure> {
    let elsewhere = player.commander_cards().into_iter();
    for name in elsewhere.filter(|name| !player.command.contains(name)) {
        let slot = s
            .commanders_of(p)
            .filter(|slot| s.name(t, slot) == name)
            .sole()
            .expect("the deal put the commander into the command zone");
        s.board()
            .place(slot, Zone::Library)
            .map_err(|_| setup_failure(scenario, "a zone is full".to_string()))?;
    }
    Ok(())
}

/// Sets the color `p` chose for their commander, how often `p` has cast it and the commander damage `p` has been dealt.
fn set_commander_history<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    scenario: &Scenario,
    p: Seat,
    player: &PlayerSetup,
) -> Result<(), Failure> {
    if player.commander_color != Colors::NONE {
        let slot = s.commander_without_color(t, p).ok_or_else(|| {
            setup_failure(
                scenario,
                format!("{p:?} has no commander whose color is chosen"),
            )
        })?;
        s.board()
            .choose_commander_color(slot, player.commander_color);
    }
    if player.commander_casts > 0 {
        let slot = s.commanders_of(p).sole().ok_or_else(|| {
            setup_failure(
                scenario,
                format!("{p:?} has no commander, or two, to have cast"),
            )
        })?;
        s.board().set_commander_casts(slot, player.commander_casts);
    }
    for (owner, &damage) in player.commander_damage.iter().enumerate() {
        if damage == 0 {
            continue;
        }
        let commander = Seat::ALL[owner];
        let slot = s.commanders_of(commander).sole().ok_or_else(|| {
            setup_failure(
                scenario,
                format!("{commander:?} has no commander, or two, to deal damage"),
            )
        })?;
        s.board().set_commander_damage(p, slot, damage);
    }
    Ok(())
}

fn place_permanent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    scenario: &Scenario,
    p: Seat,
    b: vellum_scenario_types::Permanent,
    shared: bool,
) -> Result<(), Failure> {
    let full = |_| setup_failure(scenario, "a zone is full".to_string());
    let slot = if b.token {
        s.board()
            .place_token(
                p,
                token_index(t, b.card).map_err(|message| setup_failure(scenario, message))?,
                b.face,
                &[],
            )
            .map_err(full)?
    } else {
        let slot = library_slot(s, t, p, b.card);
        if shared {
            s.claim(slot, p);
        }
        s.board().place(slot, Zone::Battlefield).map_err(full)?;
        s.board().set_face(slot, b.face);
        slot
    };
    if b.manifested {
        s.board().remember(slot, Memo::Manifested).map_err(full)?;
    } else if b.face == FaceIx::DOWN && disguised(s, t, slot) {
        // A card with disguise is face down as a disguise spell resolved (CR 702.168b).
        s.board().set_face(slot, FaceIx::DOWN_WARD);
        s.board().remember(slot, Memo::Morphed).map_err(full)?;
    }
    if b.face == FaceIx::BACK && s.copiable(slot).shape(t) == CardShape::Flip {
        let permanent = s.permanent_at(slot).expect("a permanent in the scenario");
        s.flip_permanent(permanent, true);
    }
    s.board().set_tapped(slot, b.tapped);
    s.board().set_sick(slot, b.sick);
    // A scenario's permanents entered the battlefield the turn it begins in, as its
    // setup has always had them: a permanent whose abilities are faster that turn
    // may use them so, and the scripts recorded from scenarios stop where it may.
    let permanent = s.permanent_at(slot).expect("a permanent in the scenario");
    s.track(t, Tracker::EnteredThisTurn, permanent);
    // It entered, so a permanent with echo owes its echo cost at its controller's first upkeep
    // (CR 702.30a), as it does in the other engines' scenarios.
    if t.can(Capability::Echo) {
        vellum_engine::echo_came_under_control(s, t, permanent)
            .map_err(|_| setup_failure(scenario, "the memo store is full".to_string()))?;
    }
    // CR 306.5b: a planeswalker "enters with a number of loyalty counters on it equal
    // to its printed loyalty number." CR 310.4b says the same of a battle's defense.
    let face = s.copiable(slot).turned(t, b.face).face(t);
    let printed = face
        .loyalty
        .map(|n| (CounterKind::Loyalty, n))
        .or(face.defense.map(|n| (CounterKind::Defense, n)));
    let counters = b.counters.map(|c| (c.kind, c.count)).or(printed);
    // CR 310.9a and 310.12a: a Siege's protector is an opponent of its controller, and
    // another battle's is its controller.
    if face.types.contains(vellum_card::Types::BATTLE) {
        let siege = face
            .subtypes
            .read(&vellum_card::Words::NONE)
            .contains(vellum_card::Subtype::Siege);
        let protector = if siege {
            s.players_in_turn_order_from(p, s.opponents_of(p)).next()
        } else {
            Some(p)
        };
        if let Some(protector) = protector {
            s.board()
                .remember(slot, Memo::Protector(protector))
                .map_err(full)?;
        }
    }
    if let Some((kind, n)) = counters {
        s.board()
            .set_counters(slot, kind, L::Count::from(n))
            .map_err(full)?;
    }
    let crafts = s.card_def(t, slot).is_some_and(|def| {
        (def.faces.iter()).any(|face| {
            face.abilities
                .iter()
                .any(vellum_engine::card::Ability::is_craft)
        })
    });
    for &name in b.exiled_with {
        let card = library_slot(s, t, p, name);
        if shared {
            s.claim(card, p);
        }
        s.board().place(card, Zone::Exile).map_err(full)?;
        let with = Memo::linked(LinkKind::ExiledWith, s.object_ref(slot));
        s.board().remember(card, with).map_err(full)?;
        // Its own ability exiled the card, not one it has from another card (see CR 607.5).
        if !crafts && t.can(Capability::LendsAbilities) {
            let (by, _) = s.definition(slot).record(t);
            s.note_exiling_card(t, vellum_engine::Bitboard::single(card), by)
                .map_err(full)?;
        }
        // A card with craft refers to the cards used to craft it (see CR 702.167c).
        if crafts {
            s.board()
                .remember(card, Memo::CraftMaterial)
                .map_err(full)?;
        }
    }
    Ok(())
}

/// Whether the card in `slot` has disguise, so a scenario's face-down one is a disguise spell
/// resolved.
fn disguised<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.card_def(t, slot).is_some_and(|def| {
        def.faces.first().is_some_and(|face| {
            face.casting
                .iter()
                .any(|o| matches!(o.face_down_cast(), Some((_, FaceIx::DOWN_WARD))))
        })
    })
}

fn order_library_from<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat, names: &[&str]) {
    let mut order = Vec::new();
    for &name in names {
        let slot = s
            .library(player)
            .iter()
            .copied()
            .find(|&slot| matches_name(s, t, slot, name) && !order.contains(&slot))
            .expect("the library holds the cards it lists");
        order.push(slot);
    }
    s.board().order_library(player, &order);
}

/// The game index of the token named `name`: one a card of the decks creates.
fn token_index<C: CardId>(t: &GameTable, name: &str) -> Result<C, String> {
    t.index_named(name)
        .ok_or_else(|| format!("no card of the setup creates a {name}"))
}

/// A slot in `player`'s library holding the card `name`. The decks are built from the setup,
/// so there is always one. An opened Attraction comes from the player's Attraction deck.
fn library_slot<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, name: &str) -> L::Slot {
    s.library(player)
        .iter()
        .copied()
        .find(|&slot| matches_name(s, t, slot, name))
        .or_else(|| attractions::dealt_slot(s, t, player, name))
        .expect("the deck holds every card the setup names")
}

/// Setup accepts the registry name as well as the card's name in the game.
fn matches_name<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, name: &str) -> bool {
    // An entry with marked colors is a card with those marks, and a plain name one without.
    let entry = vellum_card::DeckEntry::read(name);
    t.marked_colors(s.card_really_is(slot)) == entry.colors
        && (s.definition_name(t, slot) == entry.name || s.name(t, slot) == entry.name)
}

/// The engine's day or night for the scenario's.
pub(crate) const fn day_night(time: vellum_card::TimeOfDay) -> vellum_engine::DayNight {
    match time {
        vellum_card::TimeOfDay::Neither => vellum_engine::DayNight::Neither,
        vellum_card::TimeOfDay::Day => vellum_engine::DayNight::Day,
        vellum_card::TimeOfDay::Night => vellum_engine::DayNight::Night,
    }
}

/// The scenario's day or night for the engine's.
pub(crate) const fn time_of_day(day_night: vellum_engine::DayNight) -> vellum_card::TimeOfDay {
    match day_night {
        vellum_engine::DayNight::Neither => vellum_card::TimeOfDay::Neither,
        vellum_engine::DayNight::Day => vellum_card::TimeOfDay::Day,
        vellum_engine::DayNight::Night => vellum_card::TimeOfDay::Night,
    }
}

/// Gives each player the Ring's emblem of their setup's level and makes their setup's
/// Ring-bearer theirs (CR 701.54): a permanent they own, which a setup puts under its owner's
/// control. Every Ring-bearer is found before any emblem is given,
/// since giving one leaves the layer results to recompute.
fn ring<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    scenario: &Scenario,
    setup: &vellum_scenario_types::Setup,
) -> Result<(), Failure> {
    let mut found = Vec::new();
    for player in s.seated().in_seat_order() {
        let ours = &setup.players[player.index()];
        let emblem = match ours.ring_level {
            0 => None,
            level => match t.ring_level::<L::Card>(level.min(4)) {
                Some((card, _)) => Some(card),
                None => {
                    return Err(setup_failure(
                        scenario,
                        "a Ring level in a game with no card that makes the Ring tempt".to_owned(),
                    ));
                }
            },
        };
        let bearer = match ours.ring_bearer {
            None => None,
            Some(name) => {
                let bearer = (s.battlefield().iter().copied()).find(|&slot| {
                    s.object(slot).owner() == Some(player) && matches_name(s, t, slot, name)
                });
                let Some(bearer) = bearer else {
                    return Err(setup_failure(
                        scenario,
                        format!("no Ring-bearer {name} of theirs"),
                    ));
                };
                Some(bearer)
            }
        };
        found.push((player, emblem, bearer));
    }
    let full = |_| setup_failure(scenario, "no room for the Ring".to_owned());
    for (player, emblem, bearer) in found {
        if let Some(card) = emblem {
            s.add_emblem(player, card).map_err(full)?;
        }
        if let Some(bearer) = bearer {
            s.set_ring_bearer(player, bearer).map_err(full)?;
        }
    }
    Ok(())
}
