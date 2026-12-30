//! Which cards a scenario may name.
//!
//! A card's scenarios may name that card, its faces, its tokens and the cards its own definition
//! copies by name ([`CardDef::copies_by_name`]), basic lands and the designated props
//! ([`crate::props`]). To name any other handwritten card, a scenario must
//! list it in `Scenario::interaction`. Otherwise a card's tests would depend on another card's
//! definition with nothing in either file saying so, and a change to that card would fail
//! scenarios in files nobody thought to look at. Every declared interaction must also appear in
//! the scenario, including interactions with cards complete from the store.
//!
//! `vellum_scenario run --card` applies this to one card, so `just card check` reports it while
//! the card is being written, and each card's check ([`crate::card_check`]) fails on it in the
//! landing gate. Another card's change can break a scenario afterwards, by giving a name it
//! uses a card file or by making a listed card a prop: [`hand_written_problems`] applies this to
//! every hand-written scenario, in the landing gate through `vellum_scenario check` and in full
//! verification through `src/tests/naming.rs` too, and `tests/exhaust/every_scenario.rs` applies
//! it to the generated ones.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use serde_json::Value;
use vellum_card::{CardDef, Subtype, Supertypes, Types};
use vellum_scenario::Scenario;

use crate::{CARDS, library, props};

/// What to do about a scenario that names another card, printed with each such failure.
const FIX: &str = "Use a `Prop::` stand-in when its contract in \
                   engine/crates/vellum_card_shared/src/props.rs covers the role the card plays \
                   in the scenario. If the scenario is about how this card meets that card in \
                   particular, list that card in the scenario's `interaction`.";

/// `def`'s name, its faces' names and those of the tokens it makes and the cards it copies by name.
fn names_of(def: &'static CardDef, into: &mut BTreeSet<&'static str>) {
    into.insert(def.name);
    into.extend(
        def.faces
            .iter()
            .map(|face| face.name)
            .filter(|n| !n.is_empty()),
    );
    for &token in def.tokens {
        if !into.contains(token.name) {
            names_of(token, into);
        }
    }
    def.copies_by_name(&mut |name| {
        into.insert(name);
    });
}

/// The card called `name`, or what a card file creates under that name, such as an emblem,
/// which the rules library may list scenarios under.
fn card(name: &str) -> &'static CardDef {
    fn created(def: &'static CardDef, name: &str) -> Option<&'static CardDef> {
        def.tokens.iter().find_map(|&token| {
            (token.name == name)
                .then_some(token)
                .or_else(|| created(token, name))
        })
    }
    CARDS
        .get(name)
        .or_else(|| CARDS.cards().iter().find_map(|&def| created(def, name)))
        .unwrap_or_else(|| panic!("{name} is not a card"))
}

/// The names of handwritten cards, their faces and their tokens.
fn handwritten_names() -> &'static BTreeSet<&'static str> {
    static NAMES: OnceLock<BTreeSet<&'static str>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let mut all = BTreeSet::new();
        for &def in CARDS.cards() {
            names_of(def, &mut all);
        }
        all
    })
}

/// Whether a scenario that names `name` must declare it, unless it may name it anyway.
pub(crate) fn is_handwritten(name: &str) -> bool {
    handwritten_names().contains(name)
}

/// What every scenario may name: basic lands and the props, with their faces and tokens.
fn shared() -> &'static BTreeSet<&'static str> {
    static SHARED: OnceLock<BTreeSet<&'static str>> = OnceLock::new();
    SHARED.get_or_init(|| {
        let mut allowed = BTreeSet::new();
        for &def in CARDS.cards() {
            if def.front().supertypes.contains(Supertypes::BASIC) {
                names_of(def, &mut allowed);
            }
        }
        for prop in props::ALL {
            names_of(card(prop.card), &mut allowed);
        }
        allowed
    })
}

/// Whether any scenario may name this card without an interaction declaration.
pub(crate) fn is_shared(name: &str) -> bool {
    shared().contains(name)
}

/// The names of the rooms of every dungeon. A player who chooses one names no card, though a card
/// may be called the same: Arena is a land and a room of the Undercity.
fn rooms() -> &'static BTreeSet<&'static str> {
    static ROOMS: OnceLock<BTreeSet<&'static str>> = OnceLock::new();
    ROOMS.get_or_init(|| {
        (CARDS.cards().iter().copied())
            .flat_map(|def| std::iter::once(def).chain(def.tokens.iter().copied()))
            .flat_map(|def| def.faces)
            .flat_map(|face| face.abilities)
            .filter_map(vellum_card::Ability::room_of)
            .map(|room| room.name)
            .collect()
    })
}

/// Whether `name` is a creature type. A player who chooses one names no card, though a card may be
/// called the same: Shapeshifter is a card and a creature type.
fn is_creature_type(name: &str) -> bool {
    (Subtype::ALL.iter())
        .any(|kind| kind.name() == name && kind.card_type().contains(Types::CREATURE))
}

/// Whether these fields are the pick of a dungeon's room by its name ([`rooms`]) or of a creature
/// type ([`is_creature_type`]). A card on the
/// table is another kind of pick. A card to copy is picked by name as a room is, so one that a
/// room is named after would be read as the room: the card that offers it lists its name
/// ([`CardDef::copies_by_name`]).
fn picks_a_room_or_type(fields: &serde_json::Map<String, Value>) -> bool {
    let field = |field| fields.get(field).and_then(Value::as_str);
    field("pick") == Some("Named")
        && field("name").is_some_and(|name| rooms().contains(name) || is_creature_type(name))
}

/// The strings in a scenario's setup and actions, without the names of the rooms and
/// creature types chosen.
fn scenario_strings(scenario: &Scenario) -> BTreeSet<String> {
    fn walk(value: &Value, into: &mut BTreeSet<String>) {
        match value {
            Value::String(s) => {
                into.insert(s.clone());
            }
            Value::Array(items) => items.iter().for_each(|v| walk(v, into)),
            Value::Object(fields) if picks_a_room_or_type(fields) => {}
            Value::Object(fields) => {
                for (field, value) in fields {
                    // Enum tags (the serde `tag` of each action, pick, assertion or ending,
                    // and `variant`-serialized fields such as a zone, counter kind or subtype)
                    // can share a spelling with a card name without naming that card.
                    if !matches!(
                        field.as_str(),
                        "action"
                            | "pick"
                            | "assert"
                            | "ending"
                            | "kind"
                            | "subtype"
                            | "zone"
                            | "step"
                            | "designation"
                            | "color"
                    ) || !value.is_string()
                    {
                        walk(value, into);
                    }
                }
            }
            _ => {}
        }
    }
    let json =
        serde_json::to_value(vellum_scenario::Json(scenario)).expect("a scenario serializes");
    let mut into = BTreeSet::new();
    walk(&json["setup"], &mut into);
    walk(&json["actions"], &mut into);
    into
}

/// Declares Strip Mine as an interaction of a generated scenario that starts with one on the
/// battlefield. The generator's recipes put it there to pay each {C} of a cost, since no basic land
/// that they use makes colorless mana.
pub(crate) fn declare_colorless_land(def: &CardDef, scenario: &mut Scenario) {
    const LAND: &str = crate::names::STRIP_MINE;
    let stands = (scenario.setup.players.iter())
        .flat_map(|player| player.permanents)
        .any(|permanent| permanent.card == LAND);
    if stands && def.name != LAND && !scenario.interaction.contains(&LAND) && !is_shared(LAND) {
        scenario.interaction = Vec::leak([scenario.interaction, &[LAND]].concat());
    }
}

/// Drops from the `interaction` of a scenario of `def` each card that its setup and actions
/// never name, and each whose name `def`, one of its tokens or a shared card has too: a
/// Meteorite token beside the card Meteorite, which [`problems`] lets any scenario of `def` name.
pub(crate) fn keep_named_interactions(def: &'static CardDef, scenario: &mut Scenario) {
    if scenario.interaction.is_empty() {
        return;
    }
    let mut own = BTreeSet::new();
    names_of(def, &mut own);
    let strings = scenario_strings(scenario);
    let named = |card: &str| strings.contains(card) && !own.contains(card) && !is_shared(card);
    if !scenario.interaction.iter().all(|card| named(card)) {
        let kept: Vec<_> = (scenario.interaction.iter().copied())
            .filter(|card| named(card))
            .collect();
        scenario.interaction = Vec::leak(kept);
    }
}

/// Every hand-written scenario, those of the card files and those of the rules library, under the
/// name of the card it is listed for.
pub(crate) fn hand_written() -> impl Iterator<Item = (&'static str, &'static [Scenario])> {
    crate::scenarios().iter().copied().chain(library::by_card())
}

/// [`problems`] of every hand-written scenario, whichever card's change caused them. It plays,
/// generates and searches nothing.
pub fn hand_written_problems() -> Vec<String> {
    hand_written()
        .flat_map(|(name, scenarios)| problems(name, scenarios))
        .collect()
}

/// One line for each way the scenarios of the card called `name` break the rule above, each
/// saying how to fix it. Empty when they keep it.
pub fn problems<'a>(name: &str, scenarios: impl IntoIterator<Item = &'a Scenario>) -> Vec<String> {
    let handwritten = handwritten_names();
    let mut own = shared().clone();
    names_of(card(name), &mut own);
    // An anchor word the card's controller chooses names no card, though a card may share it.
    own.extend(card(name).faces.iter().flat_map(|face| face.anchors));
    let mut failures = Vec::new();
    for scenario in scenarios {
        let mut allowed = own.clone();
        for &other in scenario.interaction {
            names_of(card(other), &mut allowed);
        }
        let strings = scenario_strings(scenario);
        let strays: Vec<_> = strings
            .iter()
            .filter(|n| handwritten.contains(n.as_str()) && !allowed.contains(n.as_str()))
            .collect();
        if !strays.is_empty() {
            failures.push(format!(
                "{name}: \"{}\" names {strays:?}, another card's definition that it does not \
                 declare. {FIX}",
                scenario.name
            ));
        }
        for &other in scenario.interaction {
            if !strings.contains(other) {
                failures.push(format!(
                    "{name}: \"{}\" lists {other} in `interaction` but never names it. Remove it \
                     from `interaction`.",
                    scenario.name
                ));
            }
            if own.contains(other) {
                failures.push(format!(
                    "{name}: \"{}\" lists {other} in `interaction`, but it is this card, one of \
                     its tokens, a basic land or a prop, which any of its scenarios may name. \
                     Remove it from `interaction`.",
                    scenario.name
                ));
            }
        }
    }
    failures
}
