//! What the dump says of each card a scenario names: its faces' abilities, costs, casting
//! options and effects. The exporters translate decisions from these facts alone.

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;
use serde_json::Value;
use vellum_card::definition::Shape as CardShape;
use vellum_card::{
    Ability, AbilityKind, BasicLandTypes, Behavior, CardDef, CastingOption, ChoiceEffect,
    Condition, Effect, Face, FaceIx, Governed, ManaColor, ManaCost, ManaSet, Modification,
    TargetSpec, TriggerEvent, Words,
};
use vellum_scenario_types::{Action, Assertion, Pick, Scenario};

mod arrival;
mod costs;
mod leaf;
mod mana_colors;
mod names;
mod parts;
mod pick_limit;
mod targets;
use leaf::leaf;
use names::{objects_name, players_name, variant};
use parts::{
    AddedFacts, KeyedFacts, added_facts, casting_facts, keyed_facts, mana_facts, mode_targets,
    target_facts,
};
#[cfg(test)]
mod tests;

pub use costs::{CostFacts, PartFacts};
use costs::{cost_facts, part_facts};
pub use targets::TargetFacts;

/// One card: its faces, front first.
#[derive(Debug, Serialize)]
pub struct CardFacts {
    pub shape: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub fuse: bool,
    pub faces: Vec<FaceFacts>,
}

/// One face: its name, its abilities in the order scenarios number them, those it grants to
/// other objects, and its casting options in the order of a `Cast`'s `costs` bits.
#[derive(Debug, Serialize)]
pub struct FaceFacts {
    pub name: &'static str,
    /// An alternate face that can't be cast normally. Kept under its original wire name.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub transformed: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub abilities: Vec<AbilityFacts>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub grants: Vec<AbilityFacts>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub casting: Vec<CastingFacts>,
    /// The keyword costs its rule changes give spells, as "has web-slinging {G}{W}{U}".
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gives_keyed: Vec<KeyedFacts>,
    /// The keywords with an additional cost its rule changes give spells, as "has casualty 1".
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub gives_added: Vec<AddedFacts>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub additional_cost: Vec<PartFacts>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cast_condition: Option<String>,
}

/// One ability.
// A JSON record the oracle tools read: each flag is a field of its own there.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Serialize)]
pub struct AbilityFacts {
    /// As a scenario names it: `Own i` over the face's abilities, or `Grant i` over those it
    /// grants. An object's `Granted k` is the `k`th granted to it, which the game has to say.
    pub index: String,
    /// Spell, Activated, Loyalty, Mana, Triggered, Static or Replacement.
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<CostFacts>,
    /// A mana ability's mana.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub produces: Option<ManaFacts>,
    /// A mana ability's "Activate only if you control ...".
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub conditional: bool,
    /// Whether the ability is labeled Channel in Oracle text.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub channel: bool,
    /// A mana ability's "Spend this mana only ...": its mana remembers a restriction (CR 106.6).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub restricted: bool,
    /// Whether the activated ability says “Activate only once each turn.”
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub once_each_turn: bool,
    /// A boast, exhaust or power-up ability's limit: `Boast`, `Exhaust` or `PowerUp`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<&'static str>,
    /// A static ability that lets its controller cast cards for life rather than their mana cost
    /// alone, so an oracle asks nothing about the cost.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub casts_for_life: bool,
    /// A spell with this static ability can only be cast without spending mana.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub forbids_spending_mana: bool,
    /// Split second: meanwhile players may only activate mana abilities and take special actions.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub split_second: bool,
    /// A triggered ability's event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<String>,
    /// The turn step of a step or first-step trigger, such as `End`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_step: Option<String>,
    /// Whether the ability triggers once for a simultaneous group of matching zone changes.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub batched_trigger: bool,
    /// This ability is printed in the previous ability's Oracle paragraph.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub shares_paragraph: bool,
    /// A cast option that must have been paid for this trigger to fire.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_if_paid: Option<String>,
    /// Gift's enters trigger (CR 702.174b), which gives the gift and has no Oracle paragraph
    /// of its own: the keyword's line says it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub gift: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<TargetFacts>,
    /// Whether its controller chooses modes as it goes on the stack (see CR 700.2).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub modal: bool,
    /// Of a modal ability, what each printed mode targets.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mode_targets: Vec<Vec<TargetFacts>>,
    /// Its effect data's instructions, in the order written.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub instructions: Vec<Instruction>,
    /// A Rust body, which nothing can read.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub custom: bool,
    /// A static ability that sets or adds basic land types, as Blood Moon's or Urborg's: an
    /// exporter then can't name from a land's text the mana ability a payment taps.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub changes_land_types: bool,
    /// Mana that replaces the original product of a land's tap ability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaces_land_mana: Option<ManaFacts>,
    /// A replacement that may have its permanent enter as a copy (`Rewrite::EnterAsCopy`):
    /// Vellum asks one pick, or none, where an oracle may ask whether to copy first.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    /// A pair of cards exiled to copy one (`Rewrite::CopyOneExilePair`) is not: `XMage` asks about it only
    /// while two such cards lie in graveyards.
    pub enters_as_copy: bool,
    /// What it does to tokens as they are created: `"Chosen"` for one that may make them copies of
    /// a permanent its controller chooses (`Rewrite::FirstTokensAsChosenCopies`), `"Other"` for any
    /// other replacement, whose order beside it `XMage` asks for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaces_tokens: Option<&'static str>,
    /// A level up ability (CR 702.87a), which an oracle names by its keyword rather than by
    /// a cost and effect its Oracle text does not write out.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub level_up: bool,
    /// An activated ability that may be activated whenever its controller has priority
    /// (CR 117.1b), so one that attaches its Equipment is not equip (CR 702.6a).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub any_time: bool,
    /// "Saddle N", "Station" or "Outlast" (CR 702.171a, CR 702.184a, CR 702.107a): an ability
    /// an oracle names by its keyword, whose cost would otherwise read as crew's or a tap's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tap_keyword: Option<String>,
    /// A cycling ability that draws a card (CR 702.29a).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cycling: bool,
    /// The keyword of a special action taken from the hand, "Plot", "Foretell" or "Suspend"
    /// (CR 116.2f, CR 116.2h, CR 116.2k), which an oracle names by its keyword.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_action: Option<&'static str>,
    /// "Unearth", "Embalm" or "Eternalize" (CR 702.84a, CR 702.128a, CR 702.129a): a graveyard
    /// card's ability that returns it or a copy, which an oracle names by its keyword.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graveyard_keyword: Option<&'static str>,
    /// Which of reconfigure's two abilities this is (CR 702.151a), "Attach" or "Unattach",
    /// which an oracle names by its keyword rather than as an equip ability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reconfigure: Option<&'static str>,
    /// Whether it has a spell become plotted as it resolves, which the next cast says.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plots_spells: bool,
    /// Whether it is craft's ability (CR 702.167a), which an oracle names by its keyword line.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub craft: bool,
    /// "Fortify", "Aura swap", "Transmute" or "Transfigure" (CR 702.67a, CR 702.65a, CR 702.53a,
    /// CR 702.71a): a keyword whose line is its name and a mana cost, by which an oracle names
    /// the ability.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_keyword: Option<&'static str>,
}

/// The mana a mana ability adds: `amount` mana of one of `colors`, a choice among several.
#[derive(Debug, Serialize)]
pub struct ManaFacts {
    pub colors: Vec<String>,
    pub amount: u8,
}

/// One casting option, at its bit of a `Cast`'s `costs`.
#[derive(Debug, Serialize)]
pub struct CastingFacts {
    pub bit: usize,
    /// The option's `OptionKind`: Kicker, Offspring, Impending, Overload, Evoke and so on.
    pub keyword: String,
    /// Paid rather than the mana cost; else on top of it.
    pub alternative: bool,
    /// Whether the alternative is offered only in certain game states.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub conditional: bool,
    pub cost: CostFacts,
    /// The counters its cost takes from among permanents, which each oracle asks for its way.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub counters_among: Vec<PartFacts>,
    /// The cost that morph, megamorph or disguise grants for turning a permanent face up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_up: Option<CostFacts>,
    /// An overload's or cleave's changed text: the face's ability the spell has instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ability: Option<String>,
}

/// One instruction of effect data. "May", "if", "each player" and sequences only shape the
/// instructions inside them, which say `may` and name the players for whom each is done.
#[derive(Debug, Default, Serialize)]
pub struct Instruction {
    /// The vocabulary's name for it: Scry, Search, Dig, Choose, Unless, Counter, ...
    pub kind: String,
    /// Inside a "[player] may".
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub may: bool,
    /// Who does it or has it done to them: You, `EachOpponent`, `EachPlayer`, `ThatPlayer`,
    /// `Target i`, `ControllerOf ...`, `OwnerOf ...`; inside an "each player" its players.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player: Option<String>,
    /// A second set of players, as the player whose library is fatesealed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub others: Option<String>,
    /// What it is done to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objects: Option<String>,
    /// Its number: a fixed one, or the name of the expression it is read from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<Value>,
    /// How many categories a permanent keep effect asks about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_categories: Option<usize>,
    /// The limit of a choice of one card of each kind, as many as there are: `MostOfEach`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pick_limit: Option<String>,
    /// The fixed number or X divided among the targets announced during casting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub divided: Option<Value>,
    /// The printed index of the mode that divides the number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub division_mode: Option<usize>,
    /// How a change of targets changes them: `ChangeTheTarget`, `ChooseNew`, `ChangeOneTo` or
    /// `ChangeAllTo`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<String>,
    /// A choice's "you may".
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
    /// A choice made without revealing it (CR 101.4a), which each player is asked.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// A counter a choice requires on an exiled card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exile_counter: Option<String>,
    /// A dig's cards taken into the hand: a number, or `MayReveal` for "you may reveal one".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take: Option<Value>,
    /// A dig's cards put on top of the library before the rest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top: Option<u8>,
    /// Where a search or library placement puts cards, or a dig's order for the rest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rest: Option<String>,
    /// What "unless [player] pays" asks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<CostFacts>,
    /// How an offer to cast a card casts it, other than face up: `Played` for "you may play
    /// the exiled card", which plays a land as a land play.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cast_face: Option<String>,
    /// What a change of the rules governs, as `BlocksIfAble`, with the creatures it binds in
    /// `objects`: an oracle makes a block a requirement forces without being asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    /// How a created token arrives: `Tapped`, `TappedAndAttacking` or `WithCounters`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arrival: Option<String>,
    /// The colors "mana in any combination of" offers if not all five, numbered as a color
    /// choice numbers them (CR 105.1), for an oracle that asks for every amount at once.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<u8>,
}

/// The facts, with their tokens, of `card` and each card `scenario`'s setup and actions name.
pub fn named(
    cards: &[&'static CardDef],
    card: &str,
    scenario: &Scenario,
) -> BTreeMap<&'static str, CardFacts> {
    let known = known(cards);
    let mut names: Vec<&'static str> = known.get(card).map(|def| def.name).into_iter().collect();
    for player in scenario.setup.players() {
        names.extend(player.hand);
        names.extend(player.command);
        names.extend(player.commanders.into_iter().flatten());
        names.extend(player.graveyard);
        names.extend(player.exile);
        names.extend(player.ante);
        names.extend(player.library);
        names.extend(player.sideboard);
        for permanent in player.all_permanents() {
            names.push(permanent.card);
            names.extend(permanent.exiled_with);
        }
    }
    names.extend(scenario.actions.iter().filter_map(action_card));
    let mut out = BTreeMap::new();
    while let Some(name) = names.pop() {
        let Some(&def) = known.get(name) else {
            continue;
        };
        if out.contains_key(def.name) {
            continue;
        }
        names.extend(def.tokens.iter().map(|token| token.name));
        out.insert(def.name, card_facts(def));
    }
    out
}

/// The card an action names, if any.
fn action_card(action: &Action) -> Option<&'static str> {
    match *action {
        Action::PlayLand { card, .. }
        | Action::Cast { card, .. }
        | Action::Activate { card, .. }
        | Action::TurnFaceUp { card, .. }
        | Action::Unlock { card, .. }
        | Action::PlotTop { card, .. }
        | Action::CancelDelayed { card, .. }
        | Action::Assert {
            assertion:
                Assertion::CastAvailable { card, .. } | Assertion::ActivationAvailable { card, .. },
        }
        | Action::Answer {
            pick: Pick::Cast { card, .. } | Pick::Trigger { card, .. } | Pick::Door { card, .. },
            ..
        } => Some(card),
        _ => None,
    }
}

/// Every card of `cards` and every token or emblem one can create, by name.
fn known(cards: &[&'static CardDef]) -> HashMap<&'static str, &'static CardDef> {
    let mut known = HashMap::new();
    let mut work: Vec<&'static CardDef> = cards.to_vec();
    while let Some(def) = work.pop() {
        if known.insert(def.name, def).is_none() {
            work.extend(def.tokens);
        }
    }
    known
}

/// The facts of one card.
pub fn card_facts(def: &'static CardDef) -> CardFacts {
    CardFacts {
        shape: variant(&def.shape),
        fuse: matches!(def.shape, CardShape::Split { fuse: true }),
        faces: def
            .face_ixs()
            // A Room with both doors unlocked, or with neither, has only what its halves say.
            .filter(|&ix| !def.face(ix).is_doors())
            .map(|ix| {
                face_facts(
                    def.face_name(ix),
                    def.face(ix),
                    ix == FaceIx::BACK
                        && !def.shape.can_cast_back()
                        && !def.face(ix).is_prototyped()
                        && !def.face(ix).is_bestowed(),
                )
            })
            .collect(),
    }
}

fn face_facts(name: &'static str, face: &'static Face, transformed: bool) -> FaceFacts {
    let numbered = |prefix: &str, abilities: &'static [Ability]| {
        abilities
            .iter()
            .enumerate()
            .map(|(i, ability)| ability_facts(format!("{prefix} {i}"), face, ability))
            .collect()
    };
    FaceFacts {
        name,
        transformed,
        abilities: numbered("Own", face.abilities),
        grants: numbered("Grant", face.grants),
        casting: face
            .casting
            .iter()
            .enumerate()
            .map(|(bit, &option)| casting_facts(bit, option))
            .collect(),
        gives_keyed: keyed_facts(face),
        gives_added: added_facts(face),
        cast_condition: vellum_card_text::render_cast_condition(face, name),
        additional_cost: face.additional_cost.iter().map(part_facts).collect(),
    }
}

fn ability_instructions(ability: &Ability) -> (Vec<Instruction>, bool) {
    let mut instructions = Vec::new();
    let custom = match ability.body() {
        Behavior::Data(effect) => {
            walk(effect, &Shape::default(), &mut instructions);
            false
        }
        Behavior::Custom(_) => true,
    };
    // A modal spell's instructions are those of its modes, in printed order, so that code
    // that asks what a card does finds the instructions of every mode.
    if let Some(modal) = ability.modes() {
        if let Some(shared) = modal.shared {
            walk(shared, &Shape::default(), &mut instructions);
        }
        for (index, mode) in modal.modes.iter().enumerate() {
            let first = instructions.len();
            walk(mode.effect, &Shape::default(), &mut instructions);
            for instruction in &mut instructions[first..] {
                instruction.division_mode = instruction.divided.as_ref().map(|_| index);
            }
        }
    }
    (instructions, custom)
}

/// Whether the static ability lets its controller cast cards only for life.
fn casts_for_life(ability: &Ability) -> bool {
    ability.rule().is_some_and(|rule| {
        matches!(
            rule.what,
            Governed::CastExiledWithThis { pay_life: true, .. }
        )
    })
}

#[allow(
    clippy::too_many_lines,
    reason = "one entry for each field of the record"
)]
fn ability_facts(index: String, face: &Face, ability: &Ability) -> AbilityFacts {
    let kind = match ability.kind() {
        AbilityKind::Activated if ability.is_loyalty() => "Loyalty",
        AbilityKind::Spell => "Spell",
        AbilityKind::Activated => "Activated",
        AbilityKind::Mana => "Mana",
        AbilityKind::Triggered => "Triggered",
        AbilityKind::Static => "Static",
        AbilityKind::Replacement => "Replacement",
        AbilityKind::ManaChange => "ManaChange",
    };
    let (instructions, custom) = ability_instructions(ability);
    AbilityFacts {
        index,
        kind,
        cost: costs::of_ability(ability),
        produces: (ability.kind() == AbilityKind::Mana).then(|| mana_facts(ability.produces())),
        conditional: ability.only_if_you_control().is_some(),
        channel: ability.is_channel(),
        restricted: (ability.spend()).is_some_and(|restriction| !restriction.only_asked_about()),
        once_each_turn: ability.is_once_each_turn(),
        limit: ability.limit().keyword_name(),
        casts_for_life: casts_for_life(ability),
        forbids_spending_mana: ability.forbids_spending_mana(),
        split_second: ability.is_split_second(),
        trigger: ability.trigger().map(|trigger| variant(&trigger.event)),
        trigger_step: ability.trigger().and_then(|trigger| match &trigger.event {
            TriggerEvent::Step(step) | TriggerEvent::FirstStep(step) => Some(variant(step)),
            _ => None,
        }),
        batched_trigger: ability.trigger().is_some_and(|trigger| trigger.batched),
        shares_paragraph: ability.shares_paragraph(),
        trigger_if_paid: match ability.condition() {
            _ if ability.is_squad() => Some("Squad".to_owned()),
            Some(Condition::Paid(kind)) if ability.trigger().is_some() => Some(format!("{kind:?}")),
            _ => None,
        },
        gift: ability.gift().is_some_and(|(_, permanent)| permanent),
        targets: ability.targets().iter().map(target_facts).collect(),
        modal: ability.modes().is_some(),
        mode_targets: mode_targets(ability),
        instructions,
        custom,
        changes_land_types: matches!(ability.body(), Behavior::Data(effect)
        if effect.any(&|instruction| {
            matches!(instruction, Effect::Modify { modifications, .. }
                if modifications.iter().any(|m| matches!(
                    m,
                    Modification::AddEveryBasicLandType
                        | Modification::AddEveryLandType
                        | Modification::LoseLandTypes
                )))
        })) || ability.layer().is_some_and(|spec| {
            spec.modifications.iter().any(|m| match *m {
                Modification::SetLandTypeWords(_)
                | Modification::AddEveryBasicLandType
                | Modification::AddEveryLandType
                | Modification::LoseLandTypes => true,
                // The card's text as printed: what scenarios are made from.
                Modification::AddSubtypeWord(word) => {
                    BasicLandTypes::of_subtype(word.read(&Words::NONE)).is_some()
                }
                _ => false,
            })
        }),
        replaces_land_mana: match ability.changes_mana() {
            Some(vellum_card::ManaChange::ReplaceIfAtLeast { replacement, .. }) => {
                Some(mana_facts(*replacement))
            }
            _ => None,
        },
        enters_as_copy: ability.replacement().is_some_and(|r| {
            matches!(
                r.rewrite,
                vellum_card::Rewrite::EnterAsCopy { .. }
                    | vellum_card::Rewrite::EnterAsCopyWithCounter { .. }
                    | vellum_card::Rewrite::EnterAsCopyGaining { .. }
                    | vellum_card::Rewrite::EnterAsCopyWithCounters { .. }
                    | vellum_card::Rewrite::EnterAsCopyWithCopiedCounters { .. }
            )
        }),
        replaces_tokens: ability.replacement().and_then(|r| {
            if let vellum_card::Rewrite::FirstTokensAsChosenCopies(_) = r.rewrite {
                return Some("Chosen");
            }
            matches!(
                r.replaces,
                vellum_card::Replaced::Tokens { .. }
                    | vellum_card::Replaced::TokensOfSubtype { .. }
                    | vellum_card::Replaced::TokensOfSubtypes(_)
            )
            .then_some("Other")
        }),
        level_up: ability.is_level_up(),
        any_time: ability.kind() == AbilityKind::Activated
            && ability.timing() == vellum_card::Timing::Instant,
        tap_keyword: match ability.saddle_value() {
            Some(n) => Some(format!("Saddle {n}")),
            None if ability.is_outlast() => Some("Outlast".to_owned()),
            None => ability.is_station().then(|| "Station".to_owned()),
        },
        cycling: ability.is_cycling() && ability.typecycling_filter().is_none(),
        special_action: special_action(ability),
        graveyard_keyword: if ability.unearth_exile_index().is_some() {
            Some("Unearth")
        } else if ability.is_scavenge() {
            Some("Scavenge")
        } else {
            ability.graveyard_copy(face).map(|copy| match copy {
                vellum_card::GraveyardCopy::Embalm => "Embalm",
                vellum_card::GraveyardCopy::Eternalize => "Eternalize",
            })
        },
        reconfigure: match (ability.is_reconfigure(), ability.is_reconfigure_unattach()) {
            (true, true) => Some("Unattach"),
            (true, false) => Some("Attach"),
            (false, _) => None,
        },
        plots_spells: plots_spells(ability),
        craft: ability.is_craft(),
        mana_keyword: mana_keyword(ability),
    }
}

/// The name of a keyword whose line is that name and a mana cost ([`AbilityFacts::mana_keyword`]).
fn mana_keyword(ability: &Ability) -> Option<&'static str> {
    if ability.is_fortify() {
        Some("Fortify")
    } else if ability.is_aura_swap() {
        Some("Aura swap")
    } else if ability.is_transmute() {
        Some("Transmute")
    } else if ability.is_transfigure() {
        Some("Transfigure")
    } else if ability.is_commander_ninjutsu() {
        Some("Commander ninjutsu")
    } else {
        None
    }
}

/// What the instructions around one say of it.
#[derive(Clone, Default)]
struct Shape {
    may: bool,
    /// Inside an "each player": who [`Players::ThatPlayer`] stands for.
    that_player: Option<String>,
}

/// [`walk`] for a die roll: the roll, then every instruction one of its results may run.
fn walk_roll(roll: vellum_card::Roll, shape: &Shape, out: &mut Vec<Instruction>) {
    out.push(instruction("RollDie", shape));
    let rows = roll.results.iter().flat_map(|row| row.effect);
    for effect in roll.zero_or_less.iter().chain(rows) {
        walk(effect, shape, out);
    }
}

/// Appends the instructions of `effect` to `out`, in the order written.
#[allow(clippy::too_many_lines, reason = "one arm per kind of instruction")]
fn walk(effect: &Effect, shape: &Shape, out: &mut Vec<Instruction>) {
    match *effect {
        Effect::Sequence(effects) => effects.iter().for_each(|e| walk(e, shape, out)),
        Effect::Throw(throw) => {
            out.push(instruction("Throw", shape));
            walk(&Effect::Sequence(throw.hit), shape, out);
        }
        Effect::If {
            then, otherwise, ..
        } => {
            walk(then, shape, out);
            if let Some(otherwise) = otherwise {
                walk(otherwise, shape, out);
            }
        }
        // "Roll a d20", then the instructions of `zero_or_less` and every row of its results table.
        Effect::RollDie(roll) => walk_roll(roll, shape, out),
        // "Each player rolls a d20", then what is done about the results.
        Effect::Choice(ChoiceEffect::RollGroup(vellum_card::GroupRoll { then, .. })) => {
            out.push(instruction("RollDie", shape));
            walk(&Effect::Sequence(then), shape, out);
        }
        // "Flip that many coins", then what is done about them.
        Effect::Choice(ChoiceEffect::FlipCoinsRange(flips)) => {
            out.push(instruction("FlipCoins", shape));
            for effect in flips.outcomes() {
                walk(effect, shape, out);
            }
        }
        Effect::Choice(ChoiceEffect::FlipPair {
            both_heads,
            both_tails,
        }) => {
            out.push(instruction("FlipCoins", shape));
            walk(both_heads, shape, out);
            walk(both_tails, shape, out);
        }
        Effect::Choice(ChoiceEffect::FlipUntilLossOrStop { rewards }) => {
            out.push(instruction("FlipCoins", shape));
            for reward in rewards {
                walk(reward, shape, out);
            }
        }
        // "Each player votes for past or present", then what the votes do.
        Effect::Choice(
            ChoiceEffect::Vote { then, .. }
            | ChoiceEffect::SecretVote { then, .. }
            | ChoiceEffect::VoteForCards { then, .. },
        ) => {
            out.push(instruction("Vote", shape));
            walk(then, shape, out);
        }
        // Players vote or choose in secret, then what the answers do.
        Effect::Choice(choice) if let Some(outcomes) = choice.after_reveal() => {
            out.push(instruction("SecretChoice", shape));
            for outcome in outcomes {
                walk(outcome, shape, out);
            }
        }
        // One answer for each player, then what each answer does.
        Effect::Choice(choice) if let Some(effects) = choice.after_collected() => {
            out.push(instruction("CollectOptions", shape));
            for effect in effects {
                walk(effect, shape, out);
            }
        }
        Effect::Choice(ChoiceEffect::JoinMana { then }) => {
            out.push(instruction("JoinMana", shape));
            walk(then, shape, out);
        }
        Effect::RollAgain => out.push(instruction("RollAgain", shape)),
        Effect::Repeat {
            body,
            stop: vellum_card::Stop::UnlessThen { then, .. },
            ..
        } => {
            walk(body, shape, out);
            walk(then, shape, out);
        }
        // "Repeat this process X more times", or "if [condition], repeat this process": what each
        // pass does, said once.
        Effect::Repeat {
            body,
            stop: vellum_card::Stop::Times(_) | vellum_card::Stop::Unless(_),
            ..
        } => walk(body, shape, out),
        Effect::May { effect, .. } => {
            let inner = Shape {
                may: true,
                ..shape.clone()
            };
            walk(effect, &inner, out);
        }
        Effect::ForEachPlayer {
            players, effect, ..
        } => {
            let inner = Shape {
                that_player: Some(players_name(&players, shape)),
                ..shape.clone()
            };
            walk(effect, &inner, out);
        }
        // "The next time they would draw a card this turn, instead", then what they do, or the same of
        // each draw.
        Effect::ReplaceNextDraw {
            player, instead, ..
        } => {
            out.push(Instruction {
                player: Some(players_name(&player, shape)),
                ..instruction("ReplaceNextDraw", shape)
            });
            let inner = Shape {
                that_player: Some(players_name(&player, shape)),
                ..shape.clone()
            };
            walk(instead, &inner, out);
        }
        // "The next time you would lose the game this turn, instead", then what is done.
        Effect::Keyword(vellum_card::KeywordEffect::NextTime(
            vellum_card::NextTime::LoseGame { instead },
        )) => {
            out.push(instruction("ReplaceNextLoss", shape));
            walk(instead, shape, out);
        }
        // "For each of those cards", then what is done for each.
        Effect::ForEachObject { objects, effect } => {
            out.push(Instruction {
                objects: Some(objects_name(&objects)),
                ..instruction("ForEachObject", shape)
            });
            walk(effect, shape, out);
        }
        Effect::WithSavedCount(_, body) => {
            out.push(instruction("WithSavedCount", shape));
            walk(body, shape, out);
        }
        // "For each color", then the choice and the counters.
        Effect::ForEachColor(body) => {
            out.push(instruction("ForEachColor", shape));
            walk(body, shape, out);
        }
        // "[Do this] or [do that]", then each instruction it chooses among.
        Effect::OneOf(effects) => {
            out.push(instruction("OneOf", shape));
            for effect in effects {
                walk(effect, shape, out);
            }
        }
        // "[Player] faces a villainous choice", then the two instructions.
        Effect::Choice(ChoiceEffect::OneOfBy {
            player,
            effects,
            villainous: true,
        }) => {
            out.push(Instruction {
                player: Some(players_name(&player, shape)),
                ..instruction("VillainousChoice", shape)
            });
            for effect in effects {
                walk(effect, shape, out);
            }
        }
        Effect::Unless {
            effect,
            player,
            cost,
        }
        | Effect::UnlessAny {
            effect,
            players: player,
            cost,
        } => {
            out.push(Instruction {
                cost: cost_facts(&cost),
                player: Some(players_name(&player, shape)),
                ..instruction("Unless", shape)
            });
            walk(effect, shape, out);
        }
        // Each player's offer, then what happens to those who did not take it.
        Effect::EachMayPay {
            players,
            cost,
            then_unpaid,
        } => {
            out.push(Instruction {
                cost: cost_facts(&cost),
                player: Some(players_name(&players, shape)),
                ..instruction("EachMayPay", shape)
            });
            walk(then_unpaid, shape, out);
        }
        // "Discover 10", then what is said of the discovered card.
        Effect::Discover {
            then: Some(then), ..
        } => {
            out.push(leaf(effect, shape));
            walk(then, shape, out);
        }
        _ => out.push(leaf(effect, shape)),
    }
}

fn instruction(kind: &str, shape: &Shape) -> Instruction {
    Instruction {
        kind: kind.to_owned(),
        may: shape.may,
        ..Instruction::default()
    }
}

/// The keyword of a special action taken from the hand.
fn special_action(ability: &Ability) -> Option<&'static str> {
    if ability.is_plot() {
        Some("Plot")
    } else if ability.is_foretell() {
        Some("Foretell")
    } else if ability.is_suspend_x() {
        Some("Suspend")
    } else {
        ability.suspend_time().map(|_| "Suspend")
    }
}

/// Whether the ability has a spell become plotted as it resolves.
fn plots_spells(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|e| {
            matches!(
                e,
                Effect::OnStack(vellum_card::StackEffect::PlotAsResolves(_))
            )
        })
    })
}
