//! The mutation check: a neighbouring definition changes what one of the card's
//! scenarios shows.
//!
//! A definition can say a clause while no scenario shows that the clause does anything: Damn
//! once said "can't be regenerated" with no regeneration shield anywhere in its scenarios, so a
//! plain destroy would have passed every check. Each card file's check
//! ([`crate::card_check`]) builds each mutant of the card
//! ([`neighbours`]), plays the card's scenarios with the mutant in place of the card (those in
//! its file, the rules library's for it and its generated ones) in Vellum alone, and calls the
//! mutant killed when a scenario fails or gameplay differs at a scripted position. A mutant that
//! survives is a clause no scenario tells from its neighbour.
//!
//! A survivor has two remedies. Either a witness is missing, a position under which the two
//! values give different outcomes: add it to the generator (`derive::witness`), with a real
//! card implemented for it if the pool has none, or write a scenario for a card-specific
//! interaction. If both definitions always play the same way, list the mutant in
//! `EQUIVALENT` with the reason.

use std::cell::RefCell;
use vellum_engine::card::{CardDef, Types};
use vellum_engine::state::{Derived, Flag, StackEntry};

use vellum_engine::layout::Table;
use vellum_engine::{
    Bitboard, CardTable, Large, LargeSlot, Layout, Relayout, Seat, SlotId, State, Step,
};
use vellum_scenario::{Failure, Scenario, outcome_with};

use crate::CARDS;
use crate::crew::Crew;

#[cfg(test)]
mod coverage;
#[cfg(test)]
mod coverage_sequences;
mod exported;
mod neighbours;
mod witnesses;

pub use exported::{witnesses, witnesses_among};

pub(crate) use neighbours::battlefield_filters;
use neighbours::mutants;

/// The mutants no scenario can tell from their card, because the two definitions do the same
/// thing in every game: the card, the node and the neighbour as the failure names them, and
/// why. An entry a scenario kills fails its card's check too, so the list stays current.
pub const EQUIVALENT: &[(&str, &str, &str, &str)] = &[
    (
        "Stolen Uniform",
        "ability 1, trigger player",
        "Players::EachOpponent",
        "a player loses control of a permanent only when another player gains it, and every other player is an opponent",
    ),
    (
        "The Endstone",
        "ability 1",
        "round down",
        "every format starts a player at 20 or 40 life, so half of the starting life total is a whole number",
    ),
    (
        "Spider-Verse",
        "ability 1, inside, step 1",
        "Objects::This",
        "Spider-Verse is a permanent, so asking about it in place of the copy gives every copy haste. A permanent spell's copy has it either way, and haste changes nothing about an instant or sorcery spell",
    ),
    (
        "Avatar Destiny",
        "ability 2, step 2",
        "under owners",
        "the creature card comes from the library of the player who controls the trigger, and every card in a player's library is one they own",
    ),
    (
        "Parker Luck",
        "ability 0, step 2",
        "Players::EachPlayer",
        "only the two target players reveal cards in this resolution, so the cards every player revealed are the cards those two revealed",
    ),
    (
        "Shelldock Isle",
        "ability 3",
        "Players::EachOpponent",
        "the comparison finds the smallest library over both players. Reading each player's opponent's library instead swaps the two library sizes and keeps the same minimum",
    ),
    (
        "Wolfir Silverheart",
        "ability 0, condition",
        "drop condition 0",
        "Silverheart enters as an unpaired creature under the trigger controller's control. When the trigger resolves, the pair instruction already checks that the source is still an unpaired creature under that player's control",
    ),
    (
        "Wolfir Silverheart",
        "ability 1, condition",
        "drop condition 1",
        "the trigger already requires another creature to enter under Silverheart's controller, and an entering creature is unpaired. When the trigger resolves, the pair instruction checks those facts again for the entering creature",
    ),
    (
        "Wolfir Silverheart",
        "ability 1, condition",
        "condition 1 Objects::This",
        "rechecking Silverheart in place of the entering creature is equivalent to dropping that test. The trigger checks the entering creature's type and controller, it enters unpaired, and the pair instruction checks the entering creature when the trigger resolves",
    ),
    (
        "Wings of Velis Vel",
        "keyword",
        "drop CHANGELING",
        "The card build gives this kindred instant every creature type from its Oracle text. Dropping the display keyword leaves those subtypes intact, so Dragonlord's Servant still reduces its cost.",
    ),
    (
        "Phantasmal Image",
        "granted ability 0",
        "Objects::This",
        "the granted ability triggers when the Image itself becomes the target, so the object it triggered on and the object it is on are the same permanent",
    ),
    (
        "Murk Dwellers",
        "ability 0",
        "Objects::This",
        "the trigger records its source as the unblocked attacker, so both references give the bonus to the same permanent if it is still on the battlefield",
    ),
    (
        "Deeproot Warrior",
        "ability 0",
        "Objects::This",
        "the trigger fires only when Deeproot Warrior itself becomes blocked, so the object it triggered on and the object it is on are the same permanent",
    ),
    (
        "Mindslaver",
        "ability 0",
        "Players::EachPlayer",
        "controlling each player during their next turn adds only control of Mindslaver's activator by that same player, which changes nothing: a player already makes every choice of their own turn",
    ),
    (
        "Bolt Bend",
        "ability 0, rule",
        "rule governed 4",
        "Bolt Bend costs {3}{R}, and a cost reduction only removes generic mana, so reducing it by 4 takes off the same {3} as reducing it by 3",
    ),
    (
        "Invasion of Zendikar",
        "ability 0, step 1",
        "free: false",
        "its back face, Awakened Skyclave, has no mana cost, so casting it by paying its mana cost takes no mana, as casting it without paying does",
    ),
    (
        "Living End",
        "ability 2",
        "drop step 1",
        "Living End is a sorcery, so the creature that the suspend cast trigger gives haste never exists; the rules test a_creature_cast_this_way_has_haste_until_its_controller_loses_control_of_it plays it with a suspended creature",
    ),
    (
        "Living End",
        "ability 2, step 1",
        "condition negated",
        "Living End is a sorcery, so the creature that the suspend cast trigger gives haste never exists; the rules test a_creature_cast_this_way_has_haste_until_its_controller_loses_control_of_it plays it with a suspended creature",
    ),
    (
        "Living End",
        "ability 2, step 1",
        "drop condition 0",
        "The remaining condition requires the spell cast by suspend to be a creature. Living End is a sorcery, and declining to cast it leaves no spell.",
    ),
    (
        "Living End",
        "ability 2, step 1",
        "drop condition 1",
        "Giving the spell haste whenever it is cast cannot affect play. Living End resolves as a sorcery and never becomes a permanent.",
    ),
    (
        "Living End",
        "ability 2, step 1",
        "condition 1 filter types Types(1)",
        "Living End is a sorcery, so neither the artifact test nor the creature test grants it haste.",
    ),
    (
        "Living End",
        "ability 2, step 1, then",
        "0 drop",
        "Living End is a sorcery, so the creature that the suspend cast trigger gives haste never exists; the rules test a_creature_cast_this_way_has_haste_until_its_controller_loses_control_of_it plays it with a suspended creature",
    ),
    (
        "Living End",
        "ability 2, step 1",
        "condition 1 Objects::AttachedTo",
        "Living End is a sorcery spell. It cannot be attached to a creature, so testing what it is attached to also fails the creature test.",
    ),
    (
        "Living End",
        "ability 2, step 1, then",
        "Objects::AttachedTo",
        "Living End is a sorcery. The creature test fails before the haste instruction reads its object.",
    ),
    (
        "Monstrous Rage",
        "Monster: ability 0, target 0",
        "optional",
        "a Role token is never cast, so its spell ability's target spec only says what it may \
         enchant, and `attach::may_enchant` reads the spec's zone and filter, never whether the \
         target is optional",
    ),
    (
        "Trove Tracker",
        "ability 1",
        "Players::You",
        "in a game of two \"for each opponent\" runs encore's steps once, as \"for you\" does, and no step reads that player: the copy's requirement names the opponents of its owner",
    ),
    (
        "Geralf's Messenger",
        "ability 2",
        "tapped true",
        "its own replacement makes it enter tapped, so undying returning it tapped changes nothing",
    ),
    (
        "Undercity",
        "ability 8, step 2",
        "under Players::You",
        "the creature card is put onto the battlefield from its controller's library, so you own it and it enters under your control either way",
    ),
    (
        "Undercity",
        "ability 8, step 4",
        "Players::EachPlayer",
        "shuffling the opponent's library as well changes only the order of cards that no action of a scenario can read, and no card in the pool reacts to a shuffle",
    ),
    (
        "Caves of Chaos Adventurer",
        "Undercity: ability 8, step 2",
        "under Players::You",
        "the creature card is put onto the battlefield from its controller's library, so you own it and it enters under your control either way",
    ),
    (
        "Caves of Chaos Adventurer",
        "Undercity: ability 8, step 4",
        "Players::EachPlayer",
        "shuffling the opponent's library as well changes only the order of cards that no action of a scenario can read, and no card in the pool reacts to a shuffle",
    ),
    (
        "Emrakul, the Aeons Torn",
        "ability 4",
        "Players::ControllerOf",
        "the shuffle happens while Emrakul is in a graveyard, where it has no controller and \
         \"its controller\" is its owner (CR 108.4); a stolen Emrakul is never in a graveyard \
         under its thief's control, so owner and controller are the same player there",
    ),
    (
        "Dread",
        "ability 1",
        "Players::ControllerOf",
        "the shuffle happens while Dread is in a graveyard, where it has no controller and \
         \"its controller\" is its owner (CR 108.4); a stolen Dread is never in a graveyard \
         under its thief's control, so owner and controller are the same player there",
    ),
    (
        "Dread",
        "ability 1",
        "owner of Objects::AttachedTo",
        "the mutant shuffles no library, so the card goes to its owner's library unshuffled (CR 401.3): only the order of a shuffled library differs, which is random, and no card in the pool reacts to a shuffle",
    ),
    (
        "Emrakul, the Aeons Torn",
        "ability 4",
        "owner of Objects::AttachedTo",
        "the mutant shuffles no library, so the card goes to its owner's library unshuffled (CR 401.3): only the order of a shuffled library differs, which is random, and no card in the pool reacts to a shuffle",
    ),
    (
        "Green Sun's Zenith",
        "ability 0, step 1",
        "owner of Objects::AttachedTo",
        "the mutant shuffles no library, so the card goes to its owner's library unshuffled (CR 401.3): only the order of a shuffled library differs, which is random, and no card in the pool reacts to a shuffle",
    ),
    (
        "Living End",
        "ability 3, step 0, inside",
        "Players::EachOther(ThatPlayer)",
        "the step runs once for each player, so the graveyards of the other players, taken over all of those runs, are every graveyard",
    ),
    (
        "Forth Eorlingas!",
        "ability 1, trigger duration",
        "UntilYourNextTurn",
        "between cleanup and the start of your next turn, only other players can attack; \
         your creatures cannot deal combat damage to a player as blockers",
    ),
    (
        "Terminus",
        "ability 1",
        "free: true",
        "miracle's triggered ability offers the cast only for the miracle cost, an alternative cost that replaces the mana cost, and \"without paying its mana cost\" changes only a mana cost that is being paid (`with_options` in `vellum_rules/src/casting/costs.rs`), so the miracle cost is paid either way",
    ),
    (
        "Green Sun's Zenith",
        "ability 0, step 1",
        "Players::ControllerOf",
        "a card an effect puts into a library goes to its owner's library whoever shuffles it (CR 401.3), and the order a shuffle leaves is random, so a scenario sees the same library holding the spell either way",
    ),
    (
        "Tamiyo, Inquisitive Student",
        "Tamiyo, Seasoned Scholar: ability 3",
        "lasting UntilYourNextTurn",
        "the -1/-0 is given to a creature that attacks on the opponent's turn, the only turn the trigger lasts, and Tamiyo's controller's next turn begins right after that turn ends, so \"until your next turn\" and \"until end of turn\" end at the same moment",
    ),
    (
        "Ajani, Nacatl Pariah",
        "Ajani, Nacatl Avenger: ability 1, step 1",
        "filter creatures",
        "the reflexive trigger checks only the Cat Warrior creature tokens the preceding instruction creates. The implemented token replacements change only how many are created, so both filters count the same tokens",
    ),
    (
        "Gemstone Caverns",
        "ability 0, step 0",
        "under Players::You",
        "the card is in its owner's opening hand and \"you\" is that owner, so it begins the game under its owner's control either way",
    ),
    (
        "Leyline of Abundance",
        "ability 0",
        "under Players::You",
        "the card is in its owner's opening hand and \"you\" is that owner, so it begins the game under its owner's control either way",
    ),
    (
        "Leyline of the Void",
        "ability 0",
        "under Players::You",
        "the card is in its owner's opening hand and \"you\" is that owner, so it begins the game under its owner's control either way",
    ),
    (
        "Hardened Scales",
        "ability 0, replacement event",
        "Counters { objects: All([Types(Types(4)), Whose(You)]), kind: Some(PlusOne), only_effects: true }",
        "no cost or rule of a card in the pool puts +1/+1 counters on a creature: every +1/+1 \
         counter is put by an effect, so limiting the replacement to effects changes nothing",
    ),
    (
        "Kaito, Bane of Nightmares",
        "ability 0, cost",
        "drop part 0",
        "announcing the activation from hand reveals Kaito under CR 602.2a even without the reveal cost",
    ),
    (
        "Kaito, Bane of Nightmares",
        "ability 0",
        "under Players::You",
        "Kaito comes from his controller's hand, so you own him and he enters under your control either way",
    ),
    (
        "Kaito, Bane of Nightmares",
        "ability 1, modification",
        "1 SetSubtypeWord(SubtypeWord(Ninja))",
        "setting his type to creature already drops his Kaito subtype, so adding Ninja and replacing his subtypes with Ninja leave him a Ninja only",
    ),
    (
        "Aang's Iceberg",
        "ability 1, cost",
        "part 0 4",
        "waterbend can pay only the three generic mana in this activation cost",
    ),
    (
        "Swift Reconfiguration",
        "ability 2, modification",
        "0 SetSubtypeWord(SubtypeWord(Vehicle))",
        "after the Aura sets the permanent's type to artifact, Vehicle is the only artifact subtype an eligible permanent in this pool can already have",
    ),
    (
        "Swift Reconfiguration",
        "granted ability 0",
        "0 SetTypes(Types(5))",
        "crewing sets a Vehicle's types to artifact creature instead of adding them, and the \
         Aura has already made the permanent an artifact, so the two end with the same types",
    ),
    (
        "Double Major",
        "ability 0",
        "new_targets true",
        "no creature spell in the pool has a target, so a copy of one has nothing for its \
         controller to choose new targets for",
    ),
    (
        "Talon Gates of Madara",
        "ability 3",
        "under Players::You",
        "only the card's owner activates the ability from their hand, and the engine does not copy activated abilities, so the card enters under its owner's control either way",
    ),
    (
        "Mister Immortal",
        "ability 0",
        "under Players::You",
        "the card's owner activates the ability from the graveyard or exile, so the ability's \
         controller is also the returning card's owner",
    ),
    (
        "Silversmote Ghoul",
        "ability 0",
        "under Players::You",
        "the card's owner controls its graveyard trigger, so both versions return it under \
         that player's control. In the shared graveyard the card has no owner, so both \
         versions give it to the player whose ability returns it",
    ),
    (
        "Winds of Abandon",
        "ability 0, step 1",
        "Players::EachOpponent",
        "only creatures you don't control are exiled, so you control none of them and search \
         for zero cards, and a search for zero cards does nothing",
    ),
    (
        "Winds of Abandon",
        "ability 1, step 1",
        "Players::EachOpponent",
        "only creatures you don't control are exiled, so you control none of them and search \
         for zero cards, and a search for zero cards does nothing",
    ),
];

/// Mutants of cards with no hand-written scenarios that their generated scenarios kill only at
/// scripted positions, which the oracles (`XMage` and Forge) never compare: the card, "node:
/// neighbour" as [`generated`] reports them, and why no oracle-visible fact tells them apart.
/// A definition with one of these neighbours in place of the real value passes every oracle
/// check too. The list may only shrink: a scenario or snapshot fact the oracles compare removes
/// an entry, and its card's check ([`crate::card_check`]) fails for one no longer needed.
pub const ORACLE_BLIND: &[(&str, &str, &str)] = &[
    (
        "Time Spiral",
        "ability 0, step 3: Amount::Fixed(5)",
        "only a run that untaps six lands tells five from six, and the generated runs stop at \
         three picks, where the walk of alternative answers reaches its limit of runs",
    ),
    (
        "Time Spiral",
        "ability 0, step 3: Amount::Fixed(7)",
        "casting Time Spiral taps six lands, so at most six are tapped when it untaps, and \
         seven untaps those six too",
    ),
];

/// Observes transient changes that the final snapshot cannot see, such as a trigger that
/// resolves earlier, or mana that a player spends before the scenario ends.
#[derive(PartialEq, Eq)]
struct Position {
    step: Step<Large>,
    stack: Vec<StackEntry<Large>>,
    mana: [[u8; 6]; 2],
    knowledge: [Bitboard<LargeSlot>; 2],
    permanents: Vec<(LargeSlot, Derived<Large>, bool, u8)>,
    subgame_depth: usize,
}

impl Position {
    fn of<L: Layout>(state: &State<L>, step: &Step<L>) -> Self {
        let permanents = state
            .battlefield()
            .iter()
            .copied()
            .map(|slot| {
                let object = state.object(slot);
                (
                    slot.to().expect("the slot fits in Large"),
                    state.derived(slot).relayout(),
                    object.flags().has(Flag::Tapped),
                    vellum_engine::UnsignedNumber::to_u8_saturating(object.damage()),
                )
            })
            .collect();
        let knowledge = state.knowledge();
        Self {
            step: step.relayout(),
            stack: state.stack().iter().map(Relayout::relayout).collect(),
            subgame_depth: state.subgame_depth(),
            knowledge: [Seat::P0, Seat::P1].map(|seat| {
                knowledge.as_slice()[seat.index()].fold(Bitboard::EMPTY, |mut known, slot| {
                    known.insert(slot.to().expect("the slot fits in Large"));
                    known
                })
            }),
            mana: [Seat::P0, Seat::P1].map(|seat| state.player(seat).mana().amounts_u8()),
            permanents,
        }
    }
}

#[derive(PartialEq, Eq)]
struct ScenarioResult {
    snapshot: String,
    positions: Vec<Position>,
}

/// `scenario`'s result as the oracles see it: its final snapshot, with no positions. Recording
/// them copies every permanent at each decision, which a caller that compares
/// [`Seen::ByOracles`] never reads.
fn oracle_result(
    cards: &'static CardTable,
    scenario: &Scenario,
) -> Result<ScenarioResult, Failure> {
    let snapshot = outcome_with(cards, scenario, |_, _| {}, |_, _| {})?;
    Ok(ScenarioResult {
        snapshot: format!("{snapshot:?}"),
        positions: Vec::new(),
    })
}

fn result(cards: &'static CardTable, scenario: &Scenario) -> Result<ScenarioResult, Failure> {
    let positions = RefCell::new(Vec::new());
    let snapshot = outcome_with(
        cards,
        scenario,
        |state, step| positions.borrow_mut().push(Position::of(state, step)),
        |state, step| positions.borrow_mut().push(Position::of(state, step)),
    )?;
    Ok(ScenarioResult {
        snapshot: format!("{snapshot:?}"),
        positions: positions.into_inner(),
    })
}

/// What the check found for one card.
pub struct Report {
    pub card: &'static str,
    pub mutants: usize,
    /// Each survivor as "node: neighbour".
    pub survivors: Vec<String>,
    /// Each survivor that [`ORACLE_BLIND`] lists, as "node: neighbour".
    pub blind: Vec<String>,
    /// The kind of node each survivor changed (`Amount`, `Keyword`), by "node: neighbour",
    /// which `just card ingest` groups rejected cards by.
    pub kinds: std::collections::BTreeMap<String, String>,
    /// Each node no mutant changes, as `neighbours::unmutated` lists them.
    pub unmutated: Vec<String>,
}

/// Checks a card against its generated scenarios, counting only the kills the oracles
/// could see.
///
/// A generated scenario has no assertions of its own: what it shows about the card is the
/// final snapshot that the oracles compare. Its kill stands for "an oracle playing the real
/// card would disagree with this neighbour" only when the mutant fails the scenario or ends it
/// with another snapshot. A difference at a scripted position, such as which land paid an
/// equip cost, is one the oracles never compare. A Leonin Scimitar written with "Equip {0}"
/// passed every behavior check, because its generated scenarios told the `generic 0`
/// neighbour from the card only by a tapped land.
///
/// Survivors listed in [`ORACLE_BLIND`] move to [`Report::blind`].
pub fn generated(def: &'static CardDef, scenarios: &[Scenario], crew: &Crew) -> Report {
    let expected = expected_with(scenarios.iter().collect(), crew);
    let mut report = report_with(def, &expected, Seen::ByOracles, crew);
    let listed = |survivor: &String| {
        ORACLE_BLIND
            .iter()
            .any(|&(card, mutant, _)| card == def.name && mutant == survivor)
    };
    (report.blind, report.survivors) = report.survivors.into_iter().partition(listed);
    report
}

/// [`expected_with`] on this thread alone.
#[cfg(test)]
fn expected(scenarios: Vec<&Scenario>) -> Vec<(&Scenario, ScenarioResult)> {
    expected_with(scenarios, &Crew::new(1))
}

/// Each scenario that passes with the real card, with its result.
fn expected_with<'a>(
    scenarios: Vec<&'a Scenario>,
    crew: &Crew,
) -> Vec<(&'a Scenario, ScenarioResult)> {
    // A scenario that fails with the real card is reported by the card's check
    // (`crate::card_check`); it tells no mutant apart.
    let results = crew.map(&scenarios, |s| result(&CARDS, s).ok());
    (scenarios.into_iter().zip(results))
        .filter_map(|(s, result)| result.map(|result| (s, result)))
        .collect()
}

/// Which differences between a mutant's play and its card's count as a kill.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    /// Any difference Vellum can observe, at a scripted position or in the final snapshot.
    ByVellum,
    /// Only a failed scenario or a different final snapshot, which the oracles compare.
    ByOracles,
}

/// Whether `scenario` fails or plays differently from `expected` with the cards of `table`.
fn differs(
    table: &'static CardTable,
    scenario: &Scenario,
    expected: &ScenarioResult,
    seen: Seen,
) -> bool {
    std::panic::catch_unwind(|| match seen {
        Seen::ByVellum => result(table, scenario).map_or(true, |result| result != *expected),
        Seen::ByOracles => oracle_result(table, scenario)
            .map_or(true, |result| result.snapshot != expected.snapshot),
    })
    .unwrap_or(true)
}

/// Whether some scenario fails or plays differently with `mutant` in place of its card.
#[cfg(test)]
fn killed(mutant: &'static CardDef, expected: &[(&Scenario, ScenarioResult)]) -> bool {
    killed_as(mutant, expected, Seen::ByVellum)
}

fn killed_as(
    mutant: &'static CardDef,
    expected: &[(&Scenario, ScenarioResult)],
    seen: Seen,
) -> bool {
    let table = cards_with_mutant(mutant);
    expected.iter().any(|(s, r)| differs(table, s, r, seen))
}

/// A dungeon usually reaches the game through the card that brings it in.
fn cards_with_mutant(mutant: &'static CardDef) -> &'static CardTable {
    let mut overrides = vec![mutant];
    if mutant.faces[0].types.contains(Types::DUNGEON)
        && let Some(original) = CARDS.get(mutant.name)
    {
        for &maker in CARDS.cards() {
            if let Some(index) = maker
                .tokens
                .iter()
                .position(|&made| std::ptr::eq(made, original))
            {
                overrides.push(neighbours::making(maker, index, mutant));
            }
        }
    }
    Box::leak(Box::new(CardTable::overriding(
        &CARDS,
        Vec::leak(overrides),
    )))
}

/// Plays every mutant of `def` against its scenarios: those of its file, its `generated`
/// ones and the rules library's for it.
pub fn check(def: &'static CardDef, generated: &[Scenario], crew: &Crew) -> Report {
    let witnesses = witnesses::for_card(def);
    let written = crate::written_scenarios_for(def.name);
    // A shared scenario for a created card can exercise its creator's copy of the
    // definition. The scenario must name the creator as part of the interaction.
    let scenarios = crate::library::by_card()
        .filter(|&(card, _)| card == def.name || def.tokens.iter().any(|token| token.name == card))
        .flat_map(|(card, cases)| {
            cases
                .iter()
                .filter(move |case| card == def.name || case.interaction.contains(&def.name))
        });
    let scenarios = written.iter().chain(generated).chain(scenarios).collect();
    let mut expected = expected_with(scenarios, crew);
    expected.extend(witnesses.iter().map(|scenario| {
        let result = result(&CARDS, scenario)
            .unwrap_or_else(|error| panic!("{}: invalid witness: {error}", def.name));
        (scenario, result)
    }));
    report_with(def, &expected, Seen::ByVellum, crew)
}

fn report_with(
    def: &'static CardDef,
    expected: &[(&Scenario, ScenarioResult)],
    seen: Seen,
    crew: &Crew,
) -> Report {
    let all = mutants(def);
    let killed = crew.map(&all, |m| killed_as(m.def, expected, seen));
    let survived: Vec<(String, String)> = all
        .iter()
        .zip(killed)
        .filter(|&(_, killed)| !killed)
        .map(|(m, _)| {
            (
                format!("{}: {}", m.node, m.neighbour),
                format!("{:?}", m.kind),
            )
        })
        .collect();
    Report {
        card: def.name,
        mutants: all.len(),
        survivors: survived
            .iter()
            .map(|(survivor, _)| survivor.clone())
            .collect(),
        blind: Vec::new(),
        kinds: survived.into_iter().collect(),
        unmutated: neighbours::unmutated(def),
    }
}

/// A Damn whose destruction lets creatures regenerate, the clause it once shipped without,
/// is told from Damn by its generated scenarios alone: the regeneration witness gives them a
/// creature with a shield.
#[test]
fn damn_that_allows_regeneration_is_killed_by_its_generated_scenarios() {
    let damn = CARDS.get(crate::names::DAMN).expect("Damn has a file");
    let expected = expected(crate::derive::of_card(damn).iter().collect());
    let allowing: Vec<_> = mutants(damn)
        .into_iter()
        .filter(|m| m.neighbour == "Regeneration::Allowed")
        .collect();
    // Its spell and its overloaded spell each destroy.
    assert_eq!(allowing.len(), 2);
    for mutant in allowing {
        assert!(killed(mutant.def, &expected), "{} survives", mutant.node);
    }
}

/// Teferi, Hero of Dominaria's emblem is a card of its own, listed among what Teferi creates:
/// a Teferi whose emblem's trigger may target nothing is a mutant of Teferi, and its scenarios
/// tell it from Teferi.
#[test]
fn a_mutant_of_an_emblem_is_a_mutant_of_its_card() {
    let teferi = CARDS
        .get(crate::names::TEFERI_HERO_OF_DOMINARIA)
        .expect("Teferi has a file");
    let emblem = teferi.tokens[0];
    let expected = expected(crate::library::emblems::SCENARIOS.iter().collect());
    let optional: Vec<_> = mutants(teferi)
        .into_iter()
        .filter(|m| m.node == format!("{}: ability 0, target 0", emblem.name))
        .collect();
    assert_eq!(optional.len(), 1);
    let mutant = &optional[0];
    let mut made = Vec::new();
    mutant.def.creates(&mut |token| made.push(token));
    assert!(made.iter().all(|&t| std::ptr::eq(t, mutant.def.tokens[0])));
    assert!(!std::ptr::eq(mutant.def.tokens[0], emblem));
    assert!(killed(mutant.def, &expected));
}

/// A mutant only changes something a game can read. Show and Tell links what it puts onto the
/// battlefield, but nothing of a sorcery reads the link, so it has no `linked` mutant, while
/// Animate Dead, whose granted enchant ability needs the link, keeps its own. And Animate
/// Dead's granted enchant ability is never cast, so it has no mutants.
#[test]
fn mutants_change_only_what_a_game_reads() {
    let named = |card: &str| -> Vec<String> {
        let def = CARDS.get(card).expect("the card has a file");
        mutants(def)
            .into_iter()
            .map(|m| format!("{}: {}", m.node, m.neighbour))
            .collect()
    };
    let show_and_tell = named(crate::names::SHOW_AND_TELL);
    assert!(!show_and_tell.iter().any(|m| m.contains("linked")));
    let animate_dead = named(crate::names::ANIMATE_DEAD);
    assert!(animate_dead.iter().any(|m| m.ends_with("linked false")));
    assert!(
        !animate_dead
            .iter()
            .any(|m| m.starts_with("granted ability"))
    );
}

/// Shark Typhoon's token is made by an instruction that sizes it, so a mutant of the token
/// has to replace it there as well as in what the card lists, or a game's table lacks the
/// token the mutant creates.
#[test]
fn a_mutant_of_a_sized_token_creates_the_altered_token() {
    let typhoon = CARDS
        .get(crate::names::SHARK_TYPHOON)
        .expect("Shark Typhoon has a file");
    let shark = typhoon.tokens[0];
    let altered: Vec<_> = mutants(typhoon)
        .into_iter()
        .filter(|m| !std::ptr::eq(m.def.tokens[0], shark))
        .collect();
    assert!(!altered.is_empty());
    for mutant in altered {
        mutant.def.creates(&mut |made| {
            assert!(
                std::ptr::eq(made, mutant.def.tokens[0]),
                "{}: {}",
                mutant.node,
                mutant.neighbour
            );
        });
    }
}

/// An Archaeological Dig that adds any color but white, or colorless: asked which color, it
/// offers only the colors it names, so a scenario that wants white fails rather than asking
/// the engine for mana no ability makes.
#[test]
fn a_mana_ability_asks_only_for_the_colors_it_names() {
    let dig = CARDS
        .get(crate::names::ARCHAEOLOGICAL_DIG)
        .expect("Archaeological Dig has a file");
    let whiteless = mutants(dig)
        .into_iter()
        .find(|m| m.neighbour == "White to Colorless")
        .expect("a mutant of the colors it makes");
    let table = cards_with_mutant(whiteless.def);
    let scenarios = crate::derive::of_card(dig);
    let failed = scenarios
        .iter()
        .filter(|scenario| result(table, scenario).is_err())
        .count();
    assert!(failed > 0);
}
