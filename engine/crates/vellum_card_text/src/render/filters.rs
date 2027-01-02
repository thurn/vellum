//! What a [`Filter`] says, as a noun phrase: "nonland permanent an opponent controls",
//! "instant or sorcery card in your graveyard", "artifact card with mana value 1 or less";
//! and what a [`TargetSpec`] says: "up to one other target nonland permanent".

use super::Ctx;
use super::drafting::ONE_OR_MORE_OF;
use super::protection::ONE_OR_MORE_COLORS;
pub(super) use super::words::zone_name;
use super::words::{colors, keywords, list, supertypes, types};
use super::zone_moves::DISCARDED;
use crate::ChosenKind;
use crate::Types;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::target::{TargetKind, TargetSpec};

mod adventure;
mod alternatives;
mod attached_to;
mod card_types;
mod colored;
mod combat;
mod counters;
pub(super) use combat::{are_blocking, attacked};
mod divided;
mod factored;
mod keyword;
mod modified;
mod mounted;
mod names;
pub(super) use names::mana_from;
mod negated;
mod noun;
mod owner;
mod phrase;
mod stat;
mod stickers;
mod target;
mod target_compared;
mod target_whole;
pub(super) use target_compared::chosen_pronoun;
mod targets;
mod zone;
pub(super) use card_types::{is_bare_subject, names_noncreatures, need_not_be_creature};
pub(in crate::render) use colored::MOST_COMMON_COLOR;
use colored::shares_a_color;
use noun::Suffix;
pub(super) use noun::{ATTACKING_YOU, Kind, Noun};
pub(super) use target::enters_counting;
pub(super) use target_whole::on_battlefield_or_exiled;
pub(super) use zone::zone_of;
use zone::{cast_from_place, in_stack};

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
    let noun = subject(spec, words, source)?;
    if spec.other {
        return Some(format!("another {noun}"));
    }
    Some(super::words::with_article(&noun))
}

/// The same without its article, for a prompt's "up to one player".
pub fn render_optional_target_subject(
    spec: TargetSpec,
    words: &crate::Words,
    source: Option<&crate::Face>,
) -> Option<String> {
    let mut noun = subject(spec, words, source)?;
    if spec.other {
        noun.insert_str(0, "other ");
    }
    Some(noun)
}

fn subject(spec: TargetSpec, words: &crate::Words, source: Option<&crate::Face>) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(crate::AbilityKind::Spell)
    };
    if let Some(face) = source {
        ctx.this = super::self_reference(face, face.name);
    }
    let unnamed = [
        TargetSpec::any_target(),
        TargetSpec::any_target_of_opponents_choice(),
    ];
    (!unnamed.contains(&spec)).then(|| ctx.target_noun(spec))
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
    pub(super) fn add(&mut self, noun: &mut Noun, filter: Filter, kind: Kind) {
        match filter {
            // The zone of `Filter::InZone` is the noun's own ("card in your graveyard"), which
            // `Filter::Whose` says.
            Filter::Any | Filter::InZone(_) => {}
            Filter::Types(_) | Filter::Colorless | Filter::Not(&Filter::Types(_))
                if matches!(kind, Kind::Ability(_)) =>
            {
                self.of_source(noun, filter);
            }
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
            Filter::Colored => noun.numbered_suffix(
                format!("that's {ONE_OR_MORE_COLORS}"),
                format!("that are {ONE_OR_MORE_COLORS}"),
            ),
            Filter::NameNotedInDraft(card) => {
                let name = self.noted_name(card);
                noun.suffix(format!("with {name}"));
            }
            Filter::CreatureTypeNotedInDraft(card) => {
                let noted = Self::noted_type(card);
                noun.suffix(format!("of {noted}"));
            }
            Filter::CreatureTypeCountAtLeast(n) => {
                let count = super::words::number(n);
                noun.suffix(format!("with {count} or more creature types"));
            }
            Filter::ColorNotedInDraft(card) => {
                let chosen = Self::noted_colors(card);
                noun.numbered_suffix(
                    format!("that's {ONE_OR_MORE_OF} {chosen}"),
                    format!("that are {ONE_OR_MORE_OF} {chosen}"),
                );
            }
            Filter::SharesColorWithThis => noun.numbered_suffix(
                "that shares a color with it".to_owned(),
                "that each share a color with it".to_owned(),
            ),
            // The ability's "as long as" has just named the card.
            Filter::SharesColorWithLibraryTop => noun.numbered_suffix(
                "that shares a color with that card".to_owned(),
                "that share a color with that card".to_owned(),
            ),
            // "Creatures controlled by players who chose war".
            Filter::Whose(players @ Players::WhoChose(_)) => {
                let who = self.player(*players);
                noun.suffix(format!("controlled by {who}"));
            }
            Filter::SharesMostCommonColor => shares_a_color(noun, MOST_COMMON_COLOR),
            Filter::SharesColorWithLastSpellCast => {
                shares_a_color(noun, "the spell most recently cast this turn");
            }
            Filter::SharesColorWithActivationMana => {
                shares_a_color(noun, "the mana spent on this activation cost");
            }
            Filter::Whose(players) => self.add_whose(noun, *players, kind),
            // "Spells your opponents cast from graveyards": whose zone it is belongs to the words
            // about casting (`cast_from`), not to the spell.
            Filter::Owned(Players::EachPlayer) if kind == Kind::Spell => {}
            Filter::Owned(players) if kind == Kind::Card(Some(Zone::Graveyard)) => {
                self.add_whose(noun, *players, kind);
            }
            Filter::Owned(Players::EachOpponent) => owner::opponents_own(noun),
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
            Filter::Attacking | Filter::Unblocked | Filter::Blocking | Filter::Blocked => {
                combat::add_adjective(noun, filter);
            }
            Filter::AttackingAlone => noun.suffix("that's attacking alone".to_owned()),
            Filter::AttackingAnotherPlayerThan(objects) => {
                let other = self.objects(*objects);
                noun.suffix(format!("that's attacking a different player than {other}"));
            }
            Filter::AttackingYouOrYourPlaneswalkers => {
                noun.suffix(ATTACKING_YOU.to_owned());
            }
            // "Creatures attacking enchanted player".
            Filter::AttackingPlayer(Players::Enchanted) => {
                noun.suffix("attacking enchanted player".to_owned());
            }
            Filter::AttackingPlayer(players) => {
                combat::add_attacked(noun, *players);
            }
            Filter::AttackingPlayerOrPlaneswalkers(players) => {
                noun.suffix(combat::attacked_or_planeswalkers(*players).to_owned());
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
            // "That could produce any type of mana that land could produce."
            Filter::SharesOneOf([crate::SharedQuality::ManaCouldProduce], objects) => {
                let with = self.objects(*objects);
                noun.suffix(format!(
                    "that could produce any type of mana {with} could produce"
                ));
            }
            Filter::SharesOneOf(
                [crate::SharedQuality::Power, crate::SharedQuality::Toughness],
                objects,
            ) => {
                let with = self.same_name_as(*objects);
                noun.suffix(format!(
                    "with the same power and/or same toughness as {with}"
                ));
            }
            Filter::SharesOneOf(qualities, objects) => {
                let what = names::shared_qualities(qualities);
                let with = self.same_name_as(*objects);
                noun.numbered_suffix(
                    format!("that shares {what} with {with}"),
                    format!("that share {what} with {with}"),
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
            Filter::SharesColorWithObjects(objects) => {
                let with = if *objects == Objects::TriggeredOn {
                    "it".to_owned()
                } else {
                    self.objects(*objects)
                };
                noun.numbered_suffix(
                    format!("that shares a color with {with}"),
                    format!("that share a color with {with}"),
                );
            }
            Filter::CouldBeTargetedBy(_)
            | Filter::LastCardDrawnThisTurn
            | Filter::TargetedByAbilityOf(_)
            | Filter::EnchantableByAll(_)
            | Filter::CouldEnchant(_)
            | Filter::WasCast
            | Filter::Greatest(..)
            | Filter::Least(..)
            | Filter::SameNameAsSpellCastThisTurn
            | Filter::PaidWithManaFrom(_)
            | Filter::SpellCastOrdinalThisTurn(_) => noun.suffix(self.which(filter)),
            Filter::DealtDamageThisTurn => {
                noun.suffix("that was dealt damage this turn".to_owned());
            }
            Filter::DealtNoncombatDamageThisTurn => {
                noun.suffix("that was dealt noncombat damage this turn".to_owned());
            }
            Filter::HasDealtDamage => noun.suffix("that has dealt damage".to_owned()),
            Filter::HasDealtCombatDamage => {
                noun.suffix("that has dealt combat damage".to_owned());
            }
            Filter::DealtDamageAsSourceThisTurn => {
                noun.suffix("that dealt damage this turn".to_owned());
            }
            Filter::DealtDamageByMatchingThisTurn(by) => {
                noun.suffix(format!("dealt damage {}", self.damaged_by(*by)));
            }
            Filter::ControlledByDealtCombatDamageBy { sources, at_least } => {
                let who = self.damaged_controller(*sources, at_least);
                noun.suffix(who);
            }
            Filter::BlockedOrBlockedByMatchingThisTurn(by) => {
                let by = self.met_earlier(*by);
                noun.suffix(format!("that blocked or was blocked by {by} this turn"));
            }
            // Put-there-this-turn clauses render after the graveyard (`zone_moves::put_there`).
            Filter::PutIntoGraveyardThisTurn { .. }
            | Filter::PutIntoGraveyardThisCombat
            | Filter::DiscardedByYouThisTurn
            | Filter::GraveArrival(_)
                if kind == Kind::Card(Some(Zone::Graveyard)) => {}
            Filter::PutIntoGraveyardThisTurn { .. } => {
                noun.suffix("that was put into a graveyard this turn".to_owned());
            }
            Filter::DiscardedByYouThisTurn => noun.suffix(DISCARDED.to_owned()),
            Filter::ExiledWithCardsNamed(name) => {
                noun.suffix(format!("you exiled with cards named {name}"));
            }
            Filter::GraveArrival(a) => {
                noun.suffix(super::zone_moves::grave_arrival_suffix(a).to_owned());
            }
            Filter::AttackedThisTurn
            | Filter::CouldHaveAttackedThisTurn
            | Filter::BlockedThisTurn
            | Filter::AttackedOrBlockedSinceYourLastUpkeep
            | Filter::AttackedThisCombat
            | Filter::EnlistedThisCombat
            | Filter::TurnedUpThisTurn
            | Filter::Past(_)
            | Filter::EnteredThisTurn
            | Filter::CastThisTurnByYou
            | Filter::CameUnderControlThisTurn
            | Filter::EnteredSinceYourLastTurnEnded
            | Filter::EnteredUnderYouThisTurn
            | Filter::PutPlusOneCounterOnThisTurn
            | Filter::PutCounterOnThisTurn
            | Filter::DealtCombatDamageToYouThisTurn
            | Filter::AttackedYouThisTurn
            | Filter::DealtDamageToYouThisTurn
            | Filter::PutIntoGraveyardThisCombat => combat::add_history(noun, filter),
            Filter::WithCounter(_) | Filter::CountersAtLeast(..) => counters::add(noun, filter),
            Filter::Token => noun.token = true,
            Filter::RepresentedByCard => noun.card = true,
            Filter::Commander => noun.adjectives.push("commander".to_owned()),
            Filter::Named(name) => noun.suffix(format!("named {name}")),
            Filter::NameFirstPrintedIn(set) => noun.suffix(format!(
                "with a name originally printed in the {} expansion",
                set.name
            )),
            Filter::SameNameAs(objects) => {
                let that = self.same_name_as(*objects);
                noun.suffix(format!("with the same name as {that}"));
            }
            Filter::SameNameAsSplicedOnto(objects) => {
                let that = self.same_name_as(*objects);
                noun.suffix(format!("with the same name as a card spliced onto {that}"));
            }
            Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesLandTypeWith(_) => {
                self.shares_with(noun, filter, ("shares", "share"));
            }
            Filter::CastFrom(zone) if zone != Zone::Hand => {
                noun.suffix(format!("cast from {}", cast_from_place(zone)));
            }
            Filter::CastFrom(_) => noun.numbered_suffix(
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
            Filter::AttachedTo(objects) => self.add_attached_to(noun, *objects),
            Filter::AttachedToPlayer(players) => {
                let host = self.player(*players);
                noun.suffix(format!("attached to {host}"));
            }
            Filter::InCombatWith(side, objects) => noun.suffix(self.in_block(side, *objects)),
            Filter::AttackingSameAs(&Objects::This) => {
                noun.suffix("attacking the same player or planeswalker".to_owned());
            }
            Filter::AttackingSameAs(objects) => {
                let with = self.objects(*objects);
                noun.suffix(format!(
                    "attacking the same player or planeswalker as {with}"
                ));
            }
            // "With the greatest power among creatures your opponents control".
            Filter::GreatestAmong(stat, types, players) => {
                let stat = names::stat_name(stat);
                let types: Vec<String> = super::words::types(types)
                    .iter()
                    .map(|name| super::words::plural(name))
                    .collect();
                let types = super::words::list(&types, "and");
                let whose = match players {
                    Players::You => "you control",
                    Players::EachOpponent => "your opponents control",
                    _ => "on the battlefield",
                };
                noun.suffix(format!("with the greatest {stat} among {types} {whose}"));
            }
            // "With the greatest power among creatures that player controls".
            Filter::GreatestOfController(stat, types) | Filter::LeastOfController(stat, types) => {
                let extreme = if matches!(filter, Filter::LeastOfController(..)) {
                    "least"
                } else {
                    "greatest"
                };
                let stat = names::stat_name(stat);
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
            Filter::ChosenNumberIs([crate::Stat::PowerParity]) => {
                noun.suffix("with power of the chosen quality".to_owned());
            }
            Filter::ChosenNumberIs(stats) => {
                let names: Vec<String> = stats
                    .iter()
                    .map(|&stat| names::stat_name(stat).to_owned())
                    .collect();
                noun.suffix(format!(
                    "with {} equal to the chosen number",
                    super::words::list(&names, "or")
                ));
            }
            Filter::Stat { stat, cmp, value } => self.add_stat(noun, stat, cmp, value),
            Filter::Renowned => noun.adjectives.push("renowned".to_owned()),
            Filter::Goaded => noun.adjectives.push("goaded".to_owned()),
            Filter::Stickered(kind) => stickers::add(noun, kind),
            Filter::Suspected => noun.adjectives.push("suspected".to_owned()),
            Filter::Prepared => noun.adjectives.push("prepared".to_owned()),
            Filter::Warped | Filter::Foretold | Filter::Suspended | Filter::WasKicked => {
                keyword::done(noun, filter);
            }
            Filter::HasCycling
            | Filter::HasAwaken
            | Filter::HasMadness
            | Filter::HasWarp
            | Filter::HasForetell
            | Filter::HasFreerunning
            | Filter::HasMutate
            | Filter::HasCascade => keyword::has(noun, filter, kind),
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
            Filter::HasProtection => noun.suffix("with protection".to_owned()),
            Filter::HasPartner => noun.suffix("with partner".to_owned()),
            Filter::HasMorph => noun.numbered_suffix(
                "with a morph ability".to_owned(),
                "with morph abilities".to_owned(),
            ),
            Filter::HasDisturb => noun.suffix("with disturb".to_owned()),
            Filter::HasEmbalm => noun.suffix("with embalm".to_owned()),
            Filter::HasEternalize => noun.suffix("with eternalize".to_owned()),
            Filter::HasKicker => noun.suffix("with a kicker ability".to_owned()),
            Filter::HasUnearth => noun.suffix("with unearth".to_owned()),
            Filter::HasLevelUp => noun.suffix("with level up".to_owned()),
            Filter::HasModular => noun.suffix("with modular".to_owned()),
            Filter::HasFading => noun.suffix("with fading".to_owned()),
            Filter::HasCumulativeUpkeep => noun.suffix("with cumulative upkeep".to_owned()),
            Filter::HasSuspend => noun.suffix("with suspend".to_owned()),
            Filter::CreatedWithThis => noun.suffix(format!("created with {}", self.this_word())),
            Filter::ControllerControls(accepted) => {
                let kind = Kind::Permanent;
                let controlled = self.noun(*accepted, kind).indefinite(kind);
                noun.suffix(format!("whose controller controls {controlled}"));
            }
            Filter::ControllerHasAtMost(most, counted) => {
                let few = self.few_controlled(most, *counted);
                noun.suffix(format!("controlled by a player who controls {few}"));
            }
            Filter::CommanderKeyword(keyword) => noun.suffix(keyword::partner_ability(*keyword)),
            Filter::WithToxic => noun.suffix("with toxic".to_owned()),
            Filter::HasAdventure => noun.numbered_suffix(
                "that has an Adventure".to_owned(),
                "that have an Adventure".to_owned(),
            ),
            Filter::EnchantsCreature => noun.suffix("with enchant creature".to_owned()),
            Filter::Modal => noun.adjectives.push("modal".to_owned()),
            Filter::Historic => noun.adjectives.push("historic".to_owned()),
            Filter::CrewedOrSaddledThisThisTurn => noun.suffix(Self::mounted_this()),
            Filter::CrewedThisThisTurn => noun.suffix("that crewed it this turn".to_owned()),
            Filter::CrewedByThisThisTurn => {
                noun.suffix(format!("crewed by {} this turn", self.this_word()));
            }
            Filter::BandedWithThis => noun.suffix(format!("banded with {}", self.this_word())),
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
            Filter::EnchantedByAnother => {
                noun.suffix("with another Aura attached to it".to_owned());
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
            Filter::HasTapAbility => noun.numbered_suffix(
                "that has an activated ability with {T} in its cost".to_owned(),
                "that have activated abilities with {T} in their costs".to_owned(),
            ),
            Filter::HasRampage => noun.suffix("with rampage".to_owned()),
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
            Filter::ManaCostHasColor(set) => noun.with_mana_symbols(set.read(&self.words)),
            Filter::HasPhyrexianMana => noun.numbered_suffix(
                "with {H} in its mana cost".to_owned(),
                "with {H} in their mana costs".to_owned(),
            ),
            // Said after "you cast", as a zone is.
            Filter::Not(_) if kind == Kind::Spell && filter.is_cast_from_outside_hand() => {}
            Filter::Not(inner) => self.add_negated(noun, *inner, kind),
            Filter::All(filters) => {
                if self.said_as_one(noun, filters, kind)
                    || self.add_all_with_subtype_union(noun, filters, kind)
                    || self.add_both_colors(noun, filters, kind)
                    || self.add_another_opponents(noun, filters, kind)
                    || self.add_base_power_and_toughness(noun, filters, kind)
                {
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

    /// "Nonland permanents another opponent controls": an opponent's, other than the one whose
    /// permanent the triggering spell targets.
    fn add_another_opponents(&mut self, noun: &mut Noun, filters: &[Filter], kind: Kind) -> bool {
        let pair = [
            Filter::Whose(&Players::EachOpponent),
            Filter::Not(&Filter::Whose(&Players::ControllerOf(Objects::Carried))),
        ];
        if !pair.iter().all(|part| filters.contains(part)) {
            return false;
        }
        noun.suffix("another opponent controls".to_owned());
        for &each in filters.iter().filter(|part| !pair.contains(part)) {
            self.add(noun, each, kind);
        }
        true
    }

    /// Adds whose `filter` is to `noun`: the zone's owner for a card, the controller for a
    /// permanent, a spell or an ability, and "opponent" for a player.
    fn add_whose(&mut self, noun: &mut Noun, players: Players, kind: Kind) {
        if self.add_this_turn(noun, players, kind) {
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
                if matches!(
                    players,
                    Players::Who(
                        Players::EachOpponent,
                        crate::Condition::TurnOf(Players::You)
                    )
                ) {
                    noun.kinds = vec!["opponent".to_owned()];
                    noun.suffix("whose turn it is".to_owned());
                } else if players == Players::EachOpponent {
                    noun.kinds = vec!["opponent".to_owned()];
                } else if players == Players::EachTeammate {
                    noun.kinds = vec!["teammate".to_owned()];
                } else if let Players::EachOther(them) = players {
                    // "Whenever a token enters, ... target player other than its controller".
                    let entrants = *them == Players::ThatPlayer
                        && (self.ability)
                            .is_some_and(|ability| ability.names_the_entrants_controller());
                    let them = if entrants {
                        "its controller".to_owned()
                    } else {
                        self.player(*them)
                    };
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
