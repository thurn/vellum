//! What a [`Filter`] says, as a noun phrase: "nonland permanent an opponent controls",
//! "instant or sorcery card in your graveyard", "artifact card with mana value 1 or less";
//! and what a [`TargetSpec`] says: "up to one other target nonland permanent".

use super::Ctx;
pub(super) use super::words::zone_name;
use super::words::{colors, keywords, list, plural, supertypes, types, with_article};
use super::zone_moves::DISCARDED;
use crate::ChosenKind;
use crate::Types;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::target::{Abilities, TargetKind, TargetSpec};

mod adventure;
mod alternatives;
mod card_types;
mod combat;
pub(super) use combat::are_blocking;
mod divided;
mod factored;
mod keyword;
mod modified;
mod mounted;
mod names;
mod negated;
mod owner;
mod phrase;
mod stat;
mod target;
mod targets;
mod zone;
pub(super) use card_types::{is_bare_subject, names_noncreatures, need_not_be_creature};
use zone::in_stack;
pub(super) use zone::zone_of;

/// The kind of thing a filter is read over, which names it when the filter names no type:
/// "permanent", "card", "spell", "player".
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Permanent,
    /// A card in a zone other than the battlefield and the stack, the zone named when known
    /// ("in your graveyard").
    Card(Option<Zone>),
    Spell,
    Player,
    /// A source of damage, whatever zone it is in: "a red source of your choice".
    Source,
    /// An ability on the stack: "activated or triggered ability".
    Ability(Abilities),
}

impl Kind {
    /// The kind of object an instruction over a zone means: permanents on the battlefield,
    /// spells on the stack and cards elsewhere
    /// ([CR 609.2](https://yawgatog.com/resources/magic-rules/#R6092)).
    pub(super) fn of_zone(zone: Zone) -> Kind {
        match zone {
            Zone::Battlefield | Zone::Nowhere | Zone::Merged | Zone::Outside => Kind::Permanent,
            Zone::Stack => Kind::Spell,
            Zone::Library
            | Zone::Hand
            | Zone::Graveyard
            | Zone::Exile
            | Zone::Command
            | Zone::Ante => Kind::Card(Some(zone)),
        }
    }

    /// What the members of a set that pass a filter are called ([`Objects::Matching`]):
    /// permanents of a set on the battlefield, and cards of any other.
    pub(super) const fn of_matching(objects: Objects) -> Kind {
        let on_battlefield = matches!(
            objects,
            Objects::All {
                zone: Zone::Battlefield,
                ..
            } | Objects::InZoneOf {
                zone: Zone::Battlefield,
                ..
            }
        );
        if on_battlefield {
            Kind::Permanent
        } else {
            Kind::Card(None)
        }
    }
}

/// A phrase after a noun, either fixed ("you control") or agreeing with its number
/// ("with a +1/+1 counter on it" / "with +1/+1 counters on them").
#[derive(Clone)]
enum Suffix {
    Fixed(String),
    Numbered { singular: String, plural: String },
}

impl Suffix {
    fn text(&self, several: bool) -> &str {
        match self {
            Suffix::Fixed(text) => text,
            Suffix::Numbered { singular, plural } => {
                if several {
                    plural
                } else {
                    singular
                }
            }
        }
    }
}

/// The words for [`Filter::AttackingYouOrYourPlaneswalkers`] after its noun.
pub(super) const ATTACKING_YOU: &str = "attacking you and/or planeswalkers you control";

/// A noun phrase built from a filter: words before the noun, the noun or its alternatives,
/// and words after it.
#[derive(Clone, Default)]
pub(super) struct Noun {
    adjectives: Vec<String>,
    token: bool,
    /// The card types or subtypes it may be, any one of them: "creature", "enchantment",
    /// "planeswalker". Each subtype among them takes its own article ("a Plains or an
    /// Island").
    kinds: Vec<String>,
    /// Its kinds are subtypes that one article covers: "a Samurai or Warrior you control".
    one_article: bool,
    /// Things it may be, each a noun phrase of its own that ends in the head noun ("non-Avatar
    /// creature card", "planeswalker card"), in place of `kinds` where an alternative says
    /// more than a type. Each takes its own article: "a non-Avatar creature card or a
    /// planeswalker card".
    alternatives: Vec<Noun>,
    /// Words after the noun: "you control", "in your graveyard", "with mana value 2 or
    /// less".
    suffixes: Vec<Suffix>,
}

impl Noun {
    /// Says `adjective` before any other: "white" in "a white Dragon".
    pub(super) fn first_adjective(&mut self, adjective: &str) {
        self.adjectives.insert(0, adjective.to_owned());
    }

    /// Says that it is `state` ("untapped") and that you control it, where the filter did not.
    pub(super) fn of_yours(&mut self, state: &str) {
        if !self.adjectives.iter().any(|adjective| adjective == state) {
            self.adjectives.insert(0, state.to_owned());
        }
        if !self.suffixes.iter().any(|s| s.text(false) == "you control") {
            self.before_with("you control".to_owned());
        }
    }

    /// Places a suffix before "an opponent controls", "your opponents control" or "defending
    /// player controls", which Oracle text says last: "creature with flying an opponent
    /// controls". After "you control" it stays where it is.
    pub(super) fn before_opponents(&mut self, text: String) {
        let at = self.suffixes.iter().position(|suffix| {
            let said = suffix.text(false);
            said.contains("opponent") && said.contains("control")
                || said == "defending player controls"
        });
        match at {
            Some(at) => self.suffixes.insert(at, Suffix::Fixed(text)),
            None => self.suffix(text),
        }
    }

    /// Places a suffix before any `"with ..."` clause, so `"on the battlefield"` sits
    /// between `"creature"` (or `"creature you control"`) and `"with mana value ..."`.
    pub(super) fn before_with(&mut self, text: String) {
        let at = self
            .suffixes
            .iter()
            .position(|s| s.text(false).starts_with("with "))
            .unwrap_or(self.suffixes.len());
        self.suffixes.insert(at, Suffix::Fixed(text));
    }
}

/// One card that passes `filter`, with its article, as a prompt names what it takes: "an
/// artifact, creature, enchantment, or land card", "an artifact card with mana value 1 or
/// less". The text changes `words` are read through, as the ability that asks reads them.
/// Whose card it is goes unsaid, because the prompt shows the zone: "a creature card" where the
/// card reads "target creature card from your graveyard".
pub fn render_card_filter(filter: Filter, words: &crate::words::Words) -> String {
    render_card_filter_with_x(filter, words, None)
}

/// [`render_card_filter`] for a spell or ability whose X is announced: "a green creature card
/// with mana value 3 or less" where the card reads "mana value X or less", as Arena's search
/// prompt of Green Sun's Zenith says it at X = 3.
pub fn render_card_filter_with_x(
    filter: Filter,
    words: &crate::words::Words,
    x: Option<u8>,
) -> String {
    let kind = Kind::Card(None);
    card_noun(filter, words, x).indefinite(kind)
}

/// [`render_card_filter`] without its article, for a prompt's "up to one creature card".
pub fn render_optional_card_filter(filter: Filter, words: &crate::Words) -> String {
    card_noun(filter, words, None).singular(Kind::Card(None))
}

/// The same filter after a number greater than one, as in "two creature cards with
/// mana value 3 or less".
pub fn render_card_filter_plural(filter: Filter, words: &crate::Words, x: Option<u8>) -> String {
    card_noun(filter, words, x).plural(Kind::Card(None))
}

fn card_noun(filter: Filter, words: &crate::Words, x: Option<u8>) -> Noun {
    Ctx {
        words: *words,
        x,
        zone_shown: true,
        ..Ctx::bare(crate::ability::AbilityKind::Spell)
    }
    .noun(filter, Kind::Card(None))
}

/// What a target prompt names, as "a creature" or "an activated ability". `None` for any
/// target, which a prompt does not name. `source` is the face whose ability has the target, or
/// `None` for a spell's: mentor compares with "this creature's power".
pub fn render_target_subject(
    spec: TargetSpec,
    words: &crate::Words,
    source: Option<&crate::Face>,
) -> Option<String> {
    render_optional_target_subject(spec, words, source)
        .map(|noun| super::words::with_article(&noun))
}

/// The same without its article, for a prompt's "up to one player".
pub fn render_optional_target_subject(
    spec: TargetSpec,
    words: &crate::Words,
    source: Option<&crate::Face>,
) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(crate::AbilityKind::Spell)
    };
    if let Some(face) = source {
        ctx.this = super::self_reference(face, face.name);
    }
    (spec != TargetSpec::any_target()).then(|| ctx.target_noun(spec))
}

/// What a divided-damage or variable-target prompt names, as
/// `"any number of target creatures and/or planeswalkers"` (when `with_target` is true)
/// or `"any number of creatures and/or planeswalkers"` (when `with_target` is false). Without
/// the word "target", a spec with a limit names it: `"up to two creatures"`.
pub fn render_divided_recipients(
    spec: TargetSpec,
    total: u8,
    words: &crate::Words,
    with_target: bool,
) -> String {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(crate::AbilityKind::Spell)
    };
    ctx.divided_recipients_spec(spec, total, with_target)
}

impl Ctx {
    /// The noun phrase `filter` says of things of kind `kind`.
    pub(super) fn noun(&mut self, filter: Filter, kind: Kind) -> Noun {
        let mut noun = Noun::default();
        self.add(&mut noun, filter, kind);
        noun
    }

    /// Adds what `filter` says to `noun`: each entry's template.
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per filter.
    pub(super) fn add(&mut self, noun: &mut Noun, filter: Filter, kind: Kind) {
        match filter {
            // The zone of `Filter::InZone` is the noun's own ("card in your graveyard"), which
            // `Filter::Whose` says.
            Filter::Any | Filter::InZone(_) => {}
            Filter::Types(_) if matches!(kind, Kind::Ability(_)) => self.of_source(noun, filter),
            Filter::Types(Types::PERMANENT) => noun.kind_or_adjective(vec!["permanent".to_owned()]),
            Filter::Types(set) => noun.card_types(types(set)),
            Filter::Supertypes(set) => noun.supertypes(supertypes(set)),
            // "Whenever you cast a spell that has convoke".
            Filter::Keywords(crate::Keywords::CONVOKE) if kind == Kind::Spell => {
                noun.numbered_suffix(
                    "that has convoke".to_owned(),
                    "that have convoke".to_owned(),
                );
            }
            Filter::Keywords(set) => {
                noun.before_opponents(format!("with {}", list(&keywords(set), "and")));
            }
            Filter::SubtypeWord(word) => {
                noun.kind_or_adjective(vec![word.read(&self.words).name().to_owned()]);
            }
            Filter::ColorWords(set) => noun
                .adjectives
                .push(list(&colors(set.read(&self.words)), "or")),
            Filter::Colorless => noun.adjectives.push("colorless".to_owned()),
            Filter::Colored => noun.adjectives.push("colored".to_owned()),
            Filter::SharesColorWithThis => noun.numbered_suffix(
                "that shares a color with it".to_owned(),
                "that each share a color with it".to_owned(),
            ),
            Filter::Whose(players) => self.add_whose(noun, *players, kind),
            // "Spells your opponents cast from graveyards": whose zone it is belongs to the words
            // about casting (`cast_from`), not to the spell.
            Filter::Owned(Players::EachPlayer) if kind == Kind::Spell => {}
            Filter::Owned(players) if kind == Kind::Card(Some(Zone::Graveyard)) => {
                self.add_whose(noun, *players, kind);
            }
            Filter::Owned(Players::EachOpponent) => noun.suffix("your opponents own".to_owned()),
            Filter::Owned(players) => {
                let owner = self.zone_owner(*players);
                let verb = if owner == "your" {
                    "you own"
                } else {
                    "they own"
                };
                noun.suffix(verb.to_owned());
            }
            Filter::OwnedByController => noun.suffix("they own".to_owned()),
            Filter::Tapped => noun.adjectives.push("tapped".to_owned()),
            // "Attacking non-Human creature": combat comes before an excluded subtype,
            // whichever the filter names first.
            Filter::Attacking | Filter::Unblocked | Filter::Blocking | Filter::Blocked => {
                let at = (noun.adjectives.iter())
                    .position(|word| word.starts_with("non-"))
                    .unwrap_or(noun.adjectives.len());
                let said = combat::adjective(filter).map(str::to_owned);
                noun.adjectives.splice(at..at, said);
            }
            Filter::AttackingYouOrYourPlaneswalkers => {
                noun.suffix(ATTACKING_YOU.to_owned());
            }
            // "Creatures attacking enchanted player".
            Filter::AttackingPlayer(Players::Enchanted) => {
                noun.suffix("attacking enchanted player".to_owned());
            }
            Filter::AttackingPlayer(players) => {
                noun.suffix(format!("that's attacking {}", combat::attacked(*players)));
            }
            // "Battle that player protects", "each battle they protect".
            Filter::ProtectedBy(players) => {
                let protects = self.protects(*players);
                noun.suffix(protects);
            }
            Filter::ActivatedThisTurn => {
                noun.numbered_suffix(
                    "that was activated this turn".to_owned(),
                    "that were activated this turn".to_owned(),
                );
            }
            // "That shares a card type with it": the spell the ability triggered on, what was just
            // sacrificed, or the one object an effect is being done for.
            Filter::SharesCardTypeWith(objects) => {
                let with = if matches!(
                    *objects,
                    Objects::TriggeredOn | Objects::Sacrificed | Objects::Each
                ) {
                    "it".to_owned()
                } else {
                    self.objects(*objects)
                };
                noun.numbered_suffix(
                    format!("that shares a card type with {with}"),
                    format!("that share a card type with {with}"),
                );
            }
            Filter::SharesCreatureTypeWithObjects(objects) => {
                let with = if *objects == Objects::TriggeredOn {
                    "it".to_owned()
                } else {
                    self.objects(*objects)
                };
                noun.numbered_suffix(
                    format!("that shares a creature type with {with}"),
                    format!("that share a creature type with {with}"),
                );
            }
            Filter::DealtDamageThisTurn => {
                noun.suffix("that was dealt damage this turn".to_owned());
            }
            Filter::DealtNoncombatDamageThisTurn => {
                noun.suffix("that was dealt noncombat damage this turn".to_owned());
            }
            Filter::WasCast => noun.suffix("that was cast".to_owned()),
            Filter::HasDealtDamage => noun.suffix("that has dealt damage".to_owned()),
            Filter::DealtDamageAsSourceThisTurn => {
                noun.suffix("that dealt damage this turn".to_owned());
            }
            Filter::DealtCombatDamageToYouThisTurn => {
                noun.suffix("that dealt combat damage to you this turn".to_owned());
            }
            Filter::DealtDamageByMatchingThisTurn(by) => {
                let by = self.met_earlier(*by);
                noun.suffix(format!("dealt damage this turn by {by}"));
            }
            Filter::ControlledByDealtCombatDamageBy { sources, at_least } => {
                let who = self.damaged_controller(*sources, at_least);
                noun.suffix(who);
            }
            Filter::BlockedOrBlockedByMatchingThisTurn(by) => {
                let by = self.met_earlier(*by);
                noun.suffix(format!("that blocked or was blocked by {by} this turn"));
            }
            // "Creature card in your graveyard that was put there from anywhere this turn" says it
            // after the graveyard ([`super::zone_moves::put_there`]).
            Filter::PutIntoGraveyardThisTurn { .. }
            | Filter::PutIntoGraveyardThisCombat
            | Filter::DiscardedByYouThisTurn
                if kind == Kind::Card(Some(Zone::Graveyard)) => {}
            Filter::PutIntoGraveyardThisTurn { .. } => {
                noun.suffix("that was put into a graveyard this turn".to_owned());
            }
            Filter::DiscardedByYouThisTurn => noun.suffix(DISCARDED.to_owned()),
            Filter::AttackedThisTurn
            | Filter::BlockedThisTurn
            | Filter::AttackedThisCombat
            | Filter::EnteredThisTurn
            | Filter::EnteredUnderYouThisTurn
            | Filter::PutIntoGraveyardThisCombat => combat::add_history(noun, filter),
            Filter::WithCounter(Some(counter)) => {
                let name = counter.name();
                noun.numbered_suffix(
                    format!("with {} counter on it", with_article(name)),
                    format!("with {name} counters on them"),
                );
            }
            Filter::WithCounter(None) => noun.numbered_suffix(
                "with a counter on it".to_owned(),
                "with counters on them".to_owned(),
            ),
            Filter::Token => noun.token = true,
            Filter::Commander => noun.adjectives.push("commander".to_owned()),
            Filter::Named(name) => noun.suffix(format!("named {name}")),
            Filter::SameNameAs(objects) => {
                let that = self.same_name_as(*objects);
                noun.suffix(format!("with the same name as {that}"));
            }
            Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesLandTypeWith(_) => {
                self.shares_with(noun, filter, ("shares", "share"));
            }
            Filter::CastFromOwnersHand => noun.numbered_suffix(
                "that was cast from its owner's hand".to_owned(),
                "that were cast from their owners' hands".to_owned(),
            ),
            Filter::SharesNameWithAnother(other) => {
                noun.suffix(format!(
                    "with the same name as {}",
                    self.another_named(*other)
                ));
            }
            // "A creature you control with a legendary Equipment attached to it".
            Filter::EquippedWith(equipment) => {
                let mut equipment = self.noun(*equipment, Kind::Permanent);
                equipment.kind_or_adjective(vec!["Equipment".to_owned()]);
                let equipment = equipment.indefinite(Kind::Permanent);
                noun.numbered_suffix(
                    format!("with {equipment} attached to it"),
                    format!("with {equipment} attached to them"),
                );
            }
            Filter::OneOf(objects) => {
                let these = self.objects(*objects);
                noun.suffix(format!("among {these}"));
            }
            // "Each Aura and Equipment attached to it": the affected creature was just named.
            Filter::AttachedTo(Objects::AttachedTo) => noun.suffix("attached to it".to_owned()),
            Filter::AttachedTo(objects) => {
                let host = self.objects(*objects);
                noun.suffix(format!("attached to {host}"));
            }
            Filter::AttachedToPlayer(players) => {
                let host = self.player(*players);
                noun.suffix(format!("attached to {host}"));
            }
            Filter::InCombatWith(side, objects) => noun.suffix(self.in_block(side, *objects)),
            // "With the greatest power among creatures that player controls".
            Filter::GreatestOfController(stat, types) | Filter::LeastOfController(stat, types) => {
                let extreme = if matches!(filter, Filter::LeastOfController(..)) {
                    "least"
                } else {
                    "greatest"
                };
                let stat = match stat {
                    crate::Stat::ManaValue => "mana value",
                    crate::Stat::Power => "power",
                    crate::Stat::Toughness => "toughness",
                    crate::Stat::PowerPlusToughness => "total power and toughness",
                };
                let types: Vec<String> = super::words::types(types)
                    .iter()
                    .map(|name| super::words::plural(name))
                    .collect();
                let types = super::words::list(&types, "and");
                noun.suffix(format!(
                    "with the {extreme} {stat} among {types} that player controls"
                ));
            }
            Filter::Chosen(ChosenKind::CreatureType) if self.chose_type => {
                noun.chosen("of that type".to_owned());
            }
            Filter::Chosen(kind) => noun.chosen(super::chosen::filter(kind).to_owned()),
            Filter::ChosenNumberIs(stats) => {
                let names: Vec<String> = stats
                    .iter()
                    .map(|stat| match stat {
                        crate::Stat::ManaValue => "mana value".to_owned(),
                        crate::Stat::Power => "power".to_owned(),
                        crate::Stat::Toughness => "toughness".to_owned(),
                        crate::Stat::PowerPlusToughness => "total power and toughness".to_owned(),
                    })
                    .collect();
                noun.suffix(format!(
                    "with {} equal to the chosen number",
                    super::words::list(&names, "or")
                ));
            }
            Filter::Stat { stat, cmp, value } => self.add_stat(noun, stat, cmp, value),
            Filter::Renowned => noun.adjectives.push("renowned".to_owned()),
            Filter::Suspected => noun.adjectives.push("suspected".to_owned()),
            Filter::Warped | Filter::Foretold | Filter::WasKicked => keyword::done(noun, filter),
            Filter::HasWarp | Filter::HasForetell | Filter::HasFreerunning | Filter::HasMutate => {
                keyword::has(noun, filter, kind);
            }
            Filter::Unpaired => noun.adjectives.push("unpaired".to_owned()),
            // "A Ring-bearer you control": the designation is its controller's (CR 701.54e).
            Filter::RingBearer(players) => {
                noun.kinds = vec!["Ring-bearer".to_owned()];
                noun.suffix(self.controls(*players, true));
            }
            Filter::FaceDown => noun.adjectives.push("face-down".to_owned()),
            Filter::DoubleFaced => noun.adjectives.push("double-faced".to_owned()),
            Filter::Transformed => noun.adjectives.push("transformed".to_owned()),
            Filter::Nameless => noun.numbered_suffix(
                "that doesn't have a name".to_owned(),
                "that don't have a name".to_owned(),
            ),
            Filter::Saddled => noun.adjectives.push("saddled".to_owned()),
            Filter::HasFlashback => noun.suffix("with flashback".to_owned()),
            Filter::HasDisguise => noun.suffix("with disguise".to_owned()),
            Filter::HasDisturb => noun.suffix("with disturb".to_owned()),
            Filter::HasEmbalm => noun.suffix("with embalm".to_owned()),
            Filter::HasEternalize => noun.suffix("with eternalize".to_owned()),
            Filter::HasKicker => noun.suffix("with a kicker ability".to_owned()),
            Filter::HasUnearth => noun.suffix("with unearth".to_owned()),
            Filter::HasCycling => noun.suffix("with a cycling ability".to_owned()),
            Filter::WithToxic => noun.suffix("with toxic".to_owned()),
            Filter::HasAdventure => noun.numbered_suffix(
                "that has an Adventure".to_owned(),
                "that have an Adventure".to_owned(),
            ),
            Filter::Modal => noun.adjectives.push("modal".to_owned()),
            Filter::Historic => noun.adjectives.push("historic".to_owned()),
            Filter::CrewedOrSaddledThisThisTurn => noun.suffix(self.mounted_this()),
            Filter::CrewedByThisThisTurn => {
                noun.suffix(format!("crewed by {} this turn", self.this_word()));
            }
            Filter::DealtDamageByThisThisTurn => {
                noun.suffix(format!("dealt damage by {} this turn", self.this_word()));
            }
            Filter::Modified
            | Filter::Equipped
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::ColorCount(_) => modified::add(noun, filter),
            Filter::Targets { what, only } => self.add_targets(noun, *what, only),
            // Amplify's "that share a creature type with it" (CR 702.38a).
            Filter::SharesCreatureTypeWithThis => {
                noun.suffix("that shares a creature type with it".to_owned());
            }
            Filter::NoAbilities => noun.suffix("with no abilities".to_owned()),
            // "Nonlands with activated abilities".
            Filter::HasActivatedAbility => noun.numbered_suffix(
                "with an activated ability".to_owned(),
                "with activated abilities".to_owned(),
            ),
            Filter::HasNonManaActivatedAbility => noun.numbered_suffix(
                "with an activated ability that isn't a mana ability".to_owned(),
                "with activated abilities that aren't mana abilities".to_owned(),
            ),
            Filter::HasManaAbility => noun.numbered_suffix(
                "with a mana ability".to_owned(),
                "with mana abilities".to_owned(),
            ),
            Filter::CouldProduceColorless => noun.suffix("that could produce {C}".to_owned()),
            // "With mana cost {0} or {1}", as Urza's Saga says.
            Filter::ManaCostIs(costs) => {
                let each: Vec<String> = costs.iter().map(|&c| super::words::mana_text(c)).collect();
                noun.suffix(format!("with mana cost {}", list(&each, "or")));
            }
            Filter::ManaCostHasX => noun.numbered_suffix(
                "with {X} in its mana cost".to_owned(),
                "with {X} in their mana costs".to_owned(),
            ),
            Filter::Not(inner) => self.add_negated(noun, *inner, kind),
            Filter::All(filters) => {
                // "Permanent you own but don't control": yours, and an opponent's to control.
                if let [
                    Filter::Owned(Players::You),
                    Filter::Not(Filter::Whose(Players::You)),
                ] = filters
                {
                    noun.suffix("you own but don't control".to_owned());
                    return;
                }
                // "Nonland permanents you own and control".
                let yours = [Filter::Owned(&Players::You), Filter::Whose(&Players::You)];
                let both = yours.iter().all(|part| filters.contains(part));
                for &each in filters.iter().filter(|part| !both || !yours.contains(part)) {
                    self.add(noun, each, kind);
                }
                if both {
                    noun.suffix("you own and control".to_owned());
                }
            }
            Filter::AnyOf(_) if kind == Kind::Spell && filter.is_cast_zone() => {}
            Filter::AnyOf(filters) => self.add_any_of(noun, filters, kind),
        }
    }

    /// Adds whose `filter` is to `noun`: the zone's owner for a card, the controller for a
    /// permanent, a spell or an ability, and "opponent" for a player.
    fn add_whose(&mut self, noun: &mut Noun, players: Players, kind: Kind) {
        if players == Players::DealtCombatDamageByThisThisTurn {
            let this = self.this_word();
            if kind == Kind::Player {
                noun.suffix(format!("who was dealt combat damage by {this} this turn"));
            } else {
                noun.suffix(format!(
                    "whose controller was dealt combat damage by {this} this turn"
                ));
            }
            return;
        }
        match kind {
            Kind::Card(Some(zone)) => {
                let owner = self.zone_owner(players);
                noun.suffix(format!("in {owner} {}", zone_name(zone)));
            }
            // The prompt shows the cards where they lie.
            Kind::Card(None) if self.zone_shown => {}
            Kind::Card(None) => {
                let owner = self.zone_owner(players);
                noun.suffix(format!("in {owner} zones"));
            }
            Kind::Permanent | Kind::Spell | Kind::Source | Kind::Ability(_) => {
                // "A creature an opponent controls", but "creatures your opponents control".
                let who = self.controls(players, true);
                if players == Players::EachOpponent {
                    noun.numbered_suffix(who, phrase::OPPONENTS_CONTROL.to_owned());
                } else {
                    noun.suffix(who);
                }
            }
            Kind::Player => {
                if players == Players::EachOpponent {
                    noun.kinds = vec!["opponent".to_owned()];
                } else if let Players::EachOther(them) = players {
                    let them = self.player(*them);
                    noun.suffix(format!("other than {them}"));
                }
            }
        }
    }

    /// Negated filter clause, with natural wording for mana-value lower bounds.
    fn add_negated(&mut self, noun: &mut Noun, inner: Filter, kind: Kind) {
        if !self.add_negated_stat(noun, inner) {
            self.add_not(noun, inner, kind);
        }
    }

    /// Adds what "any of [filters]" says: "artifact or creature" where each alternative is a
    /// type, else each alternative as a noun phrase of its own.
    fn add_any_of(&mut self, noun: &mut Noun, filters: &[Filter], kind: Kind) {
        if self.add_special_alternatives(noun, filters) || self.add_shared(noun, filters, kind) {
            return;
        }
        // "With flying or reach": any one of several keywords.
        let words: Vec<String> = filters
            .iter()
            .filter_map(|&f| {
                let Filter::Keywords(set) = f else {
                    return None;
                };
                (keywords(set).len() == 1).then(|| keywords(set).concat())
            })
            .collect();
        if words.len() == filters.len() {
            noun.suffix(format!("with {}", list(&words, "or")));
            return;
        }
        let typed = |f: &Filter| matches!(f, Filter::Types(_) | Filter::SubtypeWord(_));
        // "A land or double-faced card": the quality stands among the types before the noun.
        if Noun::head(kind).is_some()
            && filters.contains(&Filter::DoubleFaced)
            && filters
                .iter()
                .all(|f| typed(f) || *f == Filter::DoubleFaced)
        {
            let mut kinds = Vec::new();
            for &each in filters {
                let mut one = Noun::default();
                self.add(&mut one, each, kind);
                kinds.extend(one.adjectives);
                kinds.extend(one.kinds);
            }
            noun.kind_or_adjective(kinds);
            noun.one_article = true;
            return;
        }
        // "Artifact creatures and Heroes": a pair of types is one kind of its own.
        let simple = filters.iter().all(|f| {
            typed(f)
                || matches!(f, Filter::All(parts) if parts.len() == 2 && parts.iter().all(typed))
        });
        if simple {
            let mut kinds = Vec::new();
            for &each in filters {
                let mut one = Noun::default();
                self.add(&mut one, each, kind);
                if let Filter::All(_) = each {
                    kinds.push(one.singular(kind));
                } else {
                    kinds.extend(one.kinds);
                }
            }
            noun.kind_or_adjective(kinds);
        } else if (Noun::head(kind).is_some() && kind != Kind::Player)
            || (kind == Kind::Permanent
                && filters
                    .iter()
                    .any(|&f| alternatives::leaves_out_this(f) || in_stack(f)))
        {
            noun.alternatives = filters.iter().map(|&f| self.alternative(f, kind)).collect();
            noun.shared_graveyard();
        } else {
            let each = filters.iter().map(|&f| self.noun(f, kind)).collect();
            noun.join_alternatives(each, kind);
        }
    }
}

impl Noun {
    /// Adds words directly after the head noun, before any filter qualifications.
    pub(super) fn prepend_suffix(&mut self, text: String) {
        self.suffixes.insert(0, Suffix::Fixed(text));
    }

    /// Appends a suffix that reads the same for singular and plural nouns.
    /// Whether `text` is one of the words after the noun.
    pub(super) fn has_suffix(&self, text: &str) -> bool {
        self.suffixes.iter().any(|s| s.text(false) == text)
    }

    /// Takes `text` back out of the words after the noun, where something else says it.
    pub(super) fn drop_suffix(&mut self, text: &str) {
        self.suffixes.retain(|s| s.text(false) != text);
    }

    pub(super) fn suffix(&mut self, text: String) {
        self.suffixes.push(Suffix::Fixed(text));
    }

    /// Appends a suffix whose wording agrees with whether the noun is singular or plural.
    fn numbered_suffix(&mut self, singular: String, plural: String) {
        self.suffixes.push(Suffix::Numbered { singular, plural });
    }

    /// Sets the kinds, or when they are set, says these as words before them ("artifact
    /// creature").
    pub(super) fn kind_or_adjective(&mut self, names: Vec<String>) {
        if self.kinds.is_empty() && self.alternatives.is_empty() {
            self.kinds = names;
        } else {
            self.adjectives.push(list(&names, "or"));
        }
    }

    /// The noun the kind of thing gives when the filter names none, or after the types it
    /// names ("artifact card").
    fn head(kind: Kind) -> Option<&'static str> {
        match kind {
            Kind::Permanent => None,
            Kind::Card(_) => Some("card"),
            Kind::Spell => Some("spell"),
            Kind::Player => Some("player"),
            Kind::Source => Some("source"),
            Kind::Ability(abilities) => Some(abilities.noun()),
        }
    }

    /// The phrase, one thing or several.
    fn phrase(&self, kind: Kind, several: bool) -> String {
        self.phrase_joined(kind, several, "or")
    }

    /// The phrase for every object it describes, whose kinds Oracle text joins with "and":
    /// "all artifacts and enchantments", "each artifact, creature, and enchantment".
    pub(super) fn every(&self, kind: Kind, several: bool) -> String {
        self.phrase_joined(kind, several, "and")
    }

    /// The phrase, one thing or several, with its kinds joined by `joiner`.
    pub(super) fn phrase_joined(&self, kind: Kind, several: bool, joiner: &str) -> String {
        let form = |noun: &String| if several { plural(noun) } else { noun.clone() };
        let kinds: Vec<String> = self.kinds.iter().map(form).collect();
        let head = if self.token && kind == Kind::Permanent {
            Some("token")
        } else {
            Noun::head(kind)
        };
        let named = match (kinds.as_slice(), head) {
            _ if !self.alternatives.is_empty() => {
                // "Spider spells and noncreature spells"; a count's "and/or" joins only types.
                let joiner = if joiner == "and" { "and" } else { "or" };
                self.alternatives_phrase(kind, |one| one.phrase(kind, several), joiner)
            }
            ([], None) => form(&"permanent".to_owned()),
            ([], Some(head)) => form(&head.to_owned()),
            (_, None) => list(&kinds, joiner),
            (_, Some(_)) if kind == Kind::Player => list(&kinds, joiner),
            (_, Some(head)) => format!("{} {}", list(&self.kinds, joiner), form(&head.to_owned())),
        };
        // "Noncreature, nonland card": negated types are listed with commas.
        let mut words: Vec<String> = Vec::new();
        for adjective in &self.adjectives {
            match words.last_mut() {
                Some(last) if last.starts_with("non") && adjective.starts_with("non") => {
                    last.push_str(", ");
                    last.push_str(adjective);
                }
                _ => words.push(adjective.clone()),
            }
        }
        if self.token && kind != Kind::Permanent {
            words.push("token".to_owned());
        }
        // "Commanders you control", for what the definition calls only a commander.
        if self.kinds.is_empty()
            && self.alternatives.is_empty()
            && head.is_none()
            && words.last().is_some_and(|word| word == "commander")
        {
            words.pop();
            words.push(form(&"commander".to_owned()));
        } else {
            words.push(named);
        }
        words.extend(self.suffixes.iter().map(|s| s.text(several).to_owned()));
        words.join(" ")
    }
}
