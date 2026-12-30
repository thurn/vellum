//! Rendering a definition back to Oracle-style rules text, which is compared with
//! Scryfall's Oracle text. A cheap model's typical
//! error is a plausible definition that differs from the card, and the rendered text makes
//! that error mechanical to find. The same templates give the UI the rules text of an
//! ability ([`render_ability`]).
//!
//! Every vocabulary entry has its English template here, written as an exhaustive `match`,
//! so an entry added without one does not compile. The wording follows the rules each entry
//! cites and Oracle's modern templating: an object refers to itself as "this creature" or
//! "this spell", and a legendary one by the first part of its name
//! ([CR 201.5](https://yawgatog.com/resources/magic-rules/#R2015): "Text that refers to the
//! object it's on by name means just that particular object").
//!
//! This module is for tools and the UI only. It allocates `String`s, and nothing the engine
//! runs while it plays, rollouts above all, calls it.
//!
//! - [`words`]: numbers, articles, lists, mana symbols, characteristics.
//! - [`filters`]: what a [`crate::Filter`] or [`crate::TargetSpec`] says as a noun phrase.
//! - [`references`]: objects, players, amounts and conditions.
//! - [`effects`]: one template per [`crate::Effect`] instruction, each kind of instruction
//!   in a file of its own ([`moves`], [`zones`], [`resources`], [`permissions`],
//!   [`copies`], [`modify`], [`prevention`], [`phases`]).
//! - [`costs`] and [`triggers`]: an activated ability's cost and a triggered ability's
//!   trigger.
//! - [`abilities`]: static abilities, replacements and whole abilities.
//! - [`card`]: a face's paragraphs, in Oracle's order.

mod abilities;
mod ability_costs;
mod acts;
mod added_phases;
mod amounts;
mod another;
mod ante;
mod any_player;
mod arrival;
mod assigns;
mod at_random;
mod attached;
mod attached_creature;
mod attack_keywords;
mod aura_hosts;
mod auras;
mod base_pt;
mod before_moving;
mod block_keywords;
mod blocked_by;
mod bring;
mod card;
mod cast_extras;
mod cast_face_down;
mod cast_offer;
mod choice_piles;
mod choices;
mod choosable;
mod chosen_groups;
mod chosen_later;
mod joint;
mod permanent_state;
mod reveal_capped;
pub use choosable::render_choosable;
mod card_grants;
mod champion;
mod chapter_passages;
mod chosen;
mod chosen_put;
mod clauses;
mod collected;
mod combat_passages;
mod combat_triggers;
mod combined;
mod commanders;
mod condition_last;
mod conditions;
mod copies;
mod copies_of_targets;
mod costs;
mod counter_triggers;
pub use costs::prompts::render_tapped_sharing_a_type;
pub use costs::{
    counter_payment, own_counters_paid, render_cost, render_cost_cards, render_cost_permanents,
    render_cost_spells, render_counters_among, render_counters_taken, render_materials,
    render_tapped_permanents, render_unless_counter, render_untapped_permanents,
};
pub use costs::{render_beheld, render_beheld_objects};
mod dealt;
mod designations;
mod devotion;
mod dice;
mod discover;
mod doors;
mod each_color;
mod each_player;
mod effects;
mod empower_jace;
mod equip_choice;
mod face_down;
mod fights;
mod filters;
mod granted_triggers;
mod graveyard_cast;
mod guesses;
mod hands;
mod identity;
mod instead;
mod instead_of_cost;
mod joins;
mod kept_counters;
mod keyword_effects;
mod lent;
mod lingering;
mod mana_changes;
mod mana_symbols;
mod mandatory;
mod marked;
mod mobilize;
mod modify;
mod moves;
mod named;
mod next_spell;
mod noted;
mod one_color;
mod opening;
mod ordered_sacrifice;
mod paid;
mod per_opponent;
mod permissions;
mod split_moves;
mod throw;
pub use permissions::opponents_exiled_counter_card;
mod phases;
mod player_rules;
mod players_effects;
mod plays;
mod prevention;
mod process;
mod pronouns;
mod protection;
mod put_counters;
mod random_opponent;
mod references;
mod regeneration;
mod removals;
mod replaced_draws;
mod replacement_battlefield;
mod replacements;
mod resources;
mod revealed;
mod ring;
mod rules;
mod same_is_true;
mod sectors;
mod several_targets;
mod shared_draw;
mod shared_phrases;
mod shared_subject;
mod statics;
mod taken;
mod their_next_turn;
mod this_way;
mod top_cards;
mod triggers;
mod turn_points;
mod turns;
mod unpreventable;
mod untap_steps;
mod votes;
mod watched;
mod while_attached;
mod while_it_has;
mod whole_sentences;
mod wishes;
mod wording;
pub(crate) mod words;
mod zone_moves;
mod zones;

#[cfg(test)]
mod tests;

pub use abilities::keywords::outlast_label;
pub use abilities::{
    render_devoured_quality, render_discarded_as_enters, render_gift, render_uncountered,
};
pub use arrival::{render_counters, render_created_tokens};
pub use attack_keywords::trigger_keyword_label;
pub use card::render_given_up;
#[cfg(test)]
use card::render_worded;
pub use card::{
    render, render_ability, render_ability_of, render_ability_of_read, render_ability_read,
    render_activation_of, render_anchor, render_cast_choice, render_casting_option, render_chapter,
    render_chosen_modes, render_face, render_face_read, render_granted_ability, render_mode,
};
pub use clauses::render_any_number;
pub use copies::render_form;
pub use doors::{render_instruction, render_modify_option};
pub use each_color::render_permanent_of_color;
/// A damage source with its article, as the card names it before "of your choice".
pub fn render_damage_source(filter: crate::Filter) -> String {
    Ctx::bare(AbilityKind::Spell)
        .noun(filter, filters::Kind::Source)
        .indefinite(filters::Kind::Source)
}

pub use filters::{
    render_card_filter, render_card_filter_plural, render_card_filter_with_x,
    render_divided_recipients, render_optional_card_filter, render_optional_target_subject,
    render_target_subject,
};
pub use mobilize::mobilize_trigger_label;
pub use turn_points::{render_cast_condition, render_flash_permission};
pub use words::{
    mana_text, render_by_choice_option, render_keyword, render_keywords, with_article,
};

use crate::ability::AbilityKind;
use crate::characteristics::{Subtype, Supertypes, Types};
use crate::definition::Face;
use crate::effect::Players;
use crate::target::TargetSpec;
use crate::trigger::Trigger;
use crate::words::Words;

/// How text names the one card an instruction before exiled ([`Ctx::for_each_object`]).
const EXILED_CARD: &str = "the exiled card";

struct EachObject {
    /// Whether a card is in the ability controller's own zone.
    yours: bool,
    /// How the effect refers to this object.
    reference: &'static str,
}

/// What a rendering knows as it writes one ability: whose ability it is, its targets and
/// what the text before has already said, so that a target is "target creature" the first
/// time and "it" after, and a player's things are "their" things in a sentence about them.
#[allow(clippy::struct_excessive_bools)] // Each is one fact about the text written so far.
struct Ctx {
    /// The face the ability is on, for what the ability names by its place on the face: a
    /// delayed ability ([`crate::Effect::Delay`]) or a granted one
    /// ([`crate::Modification::Grant`]). `None` renders those as marked placeholders.
    face: Option<&'static Face>,
    /// How the object refers to itself: "this creature", "Adeline", "Time Spiral".
    this: String,
    /// Whether the ability is granted to a permanent of an unspecified type. The granting
    /// face's types do not say whether that permanent is a creature.
    granted_to_any_permanent: bool,
    /// Whether the object is an Aura or an Equipment, for what it is attached to.
    attached: Attached,
    /// The ability's targets, each instance of the word "target"
    /// ([CR 115.1](https://yawgatog.com/resources/magic-rules/#R1151)).
    targets: &'static [TargetSpec],
    /// Which targets the text has named, so the next mention is "it".
    mentioned: Vec<bool>,
    /// The target a condition just named, when "its" would be ambiguous.
    named_condition_target: Option<(crate::SpecIx, String)>,
    /// The ability's trigger, for "that card" or "that spell" ([`crate::Objects::TriggeredOn`]).
    trigger: Option<&'static Trigger>,
    /// The player the clause being written is about: their library is "their library".
    subject: Option<Players>,
    /// A "may" waiting for the next clause ([`crate::Effect::May`]).
    may: bool,
    /// Whether the next clause goes on from the one before after ", then", so a subject
    /// other than you is not said again: "each player shuffles ..., then draws seven
    /// cards".
    continued: bool,
    /// How the ability words an instruction that replaces the one before it, until that
    /// instruction is written ([`crate::WordPlace::Instead`]).
    instead: Option<crate::WordPlace>,
    /// The recorded wording ([`Face::wordings`]) of the ability being written, and how many
    /// of its joins have been written.
    wording: Option<crate::Wording>,
    /// The wording of the next ability written, when it is a changed copy of the face's own,
    /// which the face cannot find by its place.
    recorded: Option<crate::Wording>,
    joins_written: usize,
    /// How many effects are being written inside one another, and whether that ever passed
    /// [`pronouns::DEEPEST`]: an effect that names an ability of the face by its place can
    /// lead back to itself in a definition no one has checked.
    nested: u8,
    endless: bool,
    /// What the marks in the text being written name ([`Ctx::naming`]).
    named_objects: std::cell::RefCell<Vec<named::NamedObject>>,
    /// The players an [`crate::Effect::ForEachPlayer`] names, when its clauses say them as
    /// their subject: "each player shuffles", not "that player shuffles".
    group: Option<Players>,
    /// Whether the instruction before acted on several objects, so "those" is "them".
    plural: bool,
    /// Whether the cards the instruction before chose ([`crate::Effect::ChooseCards`]) are in
    /// the ability controller's own hand, library or graveyard.
    those_yours: bool,
    /// What an instruction chose "up to" some of from the battlefield, so that the others are
    /// "the rest".
    chosen_among: Option<crate::Objects>,
    /// The object named by "for each", while rendering the effect on that object.
    each: Option<EachObject>,
    /// Whether the object is "it" in the text being written: in the condition of its own
    /// trigger, "when this creature dies, if it isn't a token".
    this_is_it: bool,
    /// Whether the instruction after this one says "it's still a land".
    still_land_follows: bool,
    /// Whether the next mention of the object is "it": the first instruction of its own
    /// trigger acts on it ([`Ctx::lead_names_the_actor`]).
    it_next: std::cell::Cell<bool>,
    /// Whether the text of this ability has named the object, by "it" or its name.
    this_named: std::cell::Cell<bool>,
    /// The targets named before a sentence whose first back-reference to a creature says
    /// "that creature" ([`Ctx::pronoun`]).
    that_creature: std::cell::Cell<Vec<bool>>,
    /// Whether the instruction being written names a permanent's possessive by its kind
    /// ([`Ctx::possessive_by_kind`]).
    by_kind: bool,
    /// Whether that instruction is damage.
    dealing: bool,
    /// Whether this instant, sorcery or triggered ability has just had a type chosen, which it calls "that
    /// type".
    chose_type: bool,
    /// The kind of value this ability's text last had a player choose, which a later sentence
    /// reads as "that type" or "the chosen color" ([`crate::Modification::Chosen`]).
    chose: Option<crate::ChosenKind>,
    /// Whether the text is saying what a filter leaves out: "other than that creature".
    excluding: bool,
    /// Whether the instruction that set "those" discarded them, and whether that was several
    /// cards.
    discarded: Option<bool>,
    /// Whether that discard was at random or another player's.
    discard_not_yours: bool,
    /// The player who last chose a card of their own hand to discard.
    hand_discarder: Option<crate::effect::Players>,
    /// Whether the last instruction put a card picked from among others into a hand, so that a
    /// condition about "those" asks what was put there "this way".
    taken_this_way: bool,
    /// Whether the text just said that cards were milled, joined with the shuffle before it.
    milled_this_way: bool,
    /// Whether the cards put onto the battlefield from a mill are what a delayed ability carries:
    /// "those creatures".
    carried_milled: bool,
    /// Whether a reflexive ability being written carries the spell its cast trigger
    /// triggered on: "that spell".
    carried_cast_spell: bool,
    /// Set from `discarded` once the text names this object after the discard, so "it" would
    /// mean this object: "those" is then "the discarded card".
    those_named: Option<bool>,
    /// Whether the text just named the one card revealed from the top of a library, so "those"
    /// is "that card": "You lose life equal to that card's mana value."
    revealed_card: bool,
    /// Whose library the cards in the last look came from, when the look named a library.
    looked_library: Option<Players>,
    /// Whether the reflexive ability being written is that of "tap up to one untapped creature",
    /// which calls what it carries "the tapped creature" ([`crate::JointChoice::TapOneForEach`]).
    tapped_for_each: bool,
    /// Whether the text has amassed, so "those" whose power is read is "the amassed Army's".
    amassed: bool,
    /// Whether the instruction before was a search that exiled the one card it found, so
    /// "for each of those cards" is "the exiled card": "Search your library for a card, exile
    /// it face down, then shuffle. ... you may cast the exiled card".
    exiled_one: bool,
    /// Whether the text has said every exile with this object of the ability, so that "the
    /// cards exiled with this creature" are "cards exiled this way" ([`Ctx::exile_run`]).
    linked_this_way: bool,
    carried_tokens_plural: Option<bool>,
    /// Whether a delayed ability being written carries several cards that the instruction
    /// before exiled, which it calls "the exiled cards".
    carried_exiled: bool,
    /// What a delayed ability being written carries, where the instruction before left it out:
    /// "the chosen creature" ([`Ctx::delay_for_left_out`]).
    carried_left_out: Option<String>,
    /// Whether the carried tokens are "the token" rather than "it" ([`Ctx::delay`]).
    carried_the_tokens: bool,
    /// What the text calls the card one player picked from a hand and put onto the battlefield
    /// ([`Ctx::hidden_put`]), when a later instruction refers to it: "that creature" in "That
    /// creature gains haste. Sacrifice that creature at the beginning of the next end step."
    put_from_hand: Option<String>,
    /// Whether this ability has bolstered, so that the text calls the creature it put the counters
    /// on "the chosen creature".
    bolstered: bool,
    /// Whether the controller put cards from their own hand onto the battlefield, so that a
    /// delayed return of them is to "your hand": a card is only in its owner's hand (CR 400.3).
    put_from_your_hand: bool,
    /// Whether the instruction before drew cards for "you", so a follow-up condition can say
    /// "if you draw N or more cards this way".
    drew_this_way: bool,
    /// What the instruction before did to the cards it acted on, when a condition after it
    /// may say "[a card] was [done] this way" of them: "milled".
    done_this_way: Option<&'static str>,
    /// Whether the condition being said asks what an object that has moved was.
    asked_as_it_was: bool,
    /// Whether the last mill was another player's, so that a graveyard it filled is "their".
    milled_theirs: bool,
    /// Whether the trigger's condition says that this card is in your graveyard.
    said_buried: bool,
    /// Whether the card revealed before is the top card of your own library, which is put into
    /// your hand or graveyard rather than returned to its owner's.
    revealed_yours: bool,
    /// The players the last [`crate::Effect::SacrificeChosen`] named, among whom are those "who
    /// can't" ([`Players::Unable`]).
    sacrificers: Option<Players>,
    /// What [`Players::Unpaid`] says: "each opponent who didn't sacrifice a permanent or discard
    /// a card this way", while the instruction for them is written.
    unpaid: Option<String>,
    /// What an earlier "if this permanent is attached to a creature you control" called the
    /// permanent it is attached to ("creature"), so later text says "that creature".
    attached_said: Option<String>,
    /// What "that many" says after an instruction that paid a number its player chose
    /// ([`crate::Effect::MayPayAnyCounters`]): "the amount of {E} paid this way".
    paid_this_way: Option<String>,
    /// Whether an instruction before flipped coins until one was lost
    /// ([`crate::ChoiceEffect::FlipUntilLoss`]), so that "that many" copies are one "for each
    /// flip you won".
    flipped_until_loss: bool,
    /// Whether an instruction before let a player pay a cost with {X} in it, so that the number
    /// a reflexive ability carries from it is "X".
    paid_x: bool,
    /// Whether the reflexive ability being written calls what it carries "X" ([`Ctx::paid_x`]).
    carried_x: bool,
    /// Which of two results "that many" is ([`Ctx::assign_pair`]): "that result".
    result: Option<&'static str>,
    /// What the reflexive ability being written carries, where it is named by what it is.
    carried_as: Option<crate::effect::Amount>,
    /// Whether the instruction before dealt damage, so that a following
    /// [`crate::Effect::ExiledInstead`] on filtered recipients names them as
    /// "a creature dealt damage this way".
    dealt_damage_this_way: bool,
    /// The target that another target creature fights, which a later sentence names by its
    /// whole description: two creatures were named, so "that creature" would not say which.
    fought: Option<crate::index::SpecIx>,
    /// What the life gained for a loss of life by the instruction before is called
    /// ([`Amount::ThatMany`]): "life equal to the life lost this way" or "that much life".
    lost_this_way: Option<&'static str>,
    /// The kind of permanent the instruction before destroyed every one of, for the life
    /// gained for them ([`Amount::ThatMany`]): "1 life for each creature destroyed this way".
    destroyed_this_way: Option<String>,
    /// The kind of target the instruction before destroyed, with its article, for "if a
    /// creature you controlled was destroyed this way".
    destroyed_target: Option<String>,
    /// Whether an "if [it] is dealt excess damage this way" came before, so that the amount of
    /// that damage ([`Amount::ExcessDamage`]) is "that much" in what follows.
    excess_named: bool,
    /// Who [`Players::ThatPlayer`] is where the text says more than "that player": "that
    /// source's controller" ([`Ctx::when_prevented`]).
    that_player: Option<&'static str>,
    /// What an [`crate::Effect::ForEachColor`] put on what it chose, for a condition that counts
    /// them: "+1/+1 counters", and "Dragons".
    put_for_colors: Option<(String, String)>,
    /// What the instruction before exiled every object of a kind, for an amount that counts
    /// them ([`Amount::ThatMany`]): "the number of creatures exiled this way".
    exiled_this_way: Option<String>,
    counted_exile: Option<crate::Zone>,
    /// The kind of permanent the instruction before returned every one of to its owner's hand,
    /// for a condition about them: "creature" of "a creature returned this way".
    returned_this_way: Option<String>,
    /// What the instruction before shuffled into a library, for the life gained for them
    /// ([`Amount::ThatMany`]): "the number of cards shuffled into your library this way".
    shuffled_this_way: Option<String>,
    /// Whether a clause of the ability so far had a player other than "you" as its subject,
    /// so that the outcome of a condition about something else says "you": "target player
    /// mills a card. If a card with the chosen name was milled this way, you draw two cards."
    other_subject: bool,
    /// Whether the next player clause names "you" as its subject ([`Ctx::clause`]).
    state_you: bool,
    /// Whether the instruction being written follows "if you do", which already names "you".
    after_if_you_do: bool,
    /// Whether the ability being written works only in a graveyard, so that "this card" is
    /// in its owner's graveyard.
    in_graveyard: bool,
    /// The text changes the color words and subtypes are read through
    /// ([`crate::words`]). A rendering of a definition reads its printed text.
    words: Words,
    /// The announced value of X, where a prompt names a filter as it reads once X is known
    /// ("mana value 3 or less" for X = 3). Unset, X is written as the letter.
    x: Option<u8>,
    /// Whether a prompt shows the cards a filter describes in their zone, so that the words
    /// leave out whose zone it is.
    zone_shown: bool,
    /// What X stands for where the ability being written said "X" for an amount, so that its
    /// paragraph ends ", where X is this creature's power" ([`Ctx::paragraph`]): "mana value X
    /// or less" of [`crate::StatValue::SourcePower`], or any number of
    /// [`crate::Objects::Sacrificed`].
    x_is: Option<String>,
    /// Whether the ability being written calls its amount X ([`Ability::where_x`]).
    where_x: bool,
    /// Whether the mana of the activation cost being written is its total, so that its amounts
    /// ([`crate::CostPart::GenericMana`]) are in it already ([`render_activation_of`]).
    mana_totaled: bool,
    /// For a modification that ends with the turn, whether it changes numbers by an amount
    /// that varies.
    lasts_turn: Option<bool>,
    /// Whether the ability being written names a damage recipient first
    /// ([`Ability::recipient_first`]).
    recipient_first: bool,
    /// Whether the triggered ability being written has asked what the defending player
    /// controls, so that it calls them "that player" afterwards.
    defender_named: bool,
    /// Whether the reflexive ability being written belongs to an attack or block trigger that
    /// carries the defending player (see CR 508.5).
    reflexive_defending_player: bool,
    /// What the ability being written last sacrificed as an instruction, for
    /// [`crate::Objects::Sacrificed`]: "creature" in "the sacrificed creature".
    sacrificed: Option<String>,
    /// Whether that was the object the ability is on: "the number of counters on this creature".
    sacrificed_this: bool,
    /// What the reflexive ability being written carries, where a payment before it sacrificed that:
    /// "Aura" in "a copy of that Aura".
    carried_sacrificed: Option<String>,
    /// The ability being written, so that a copy exception giving that same ability says
    /// "it has this ability" ([`crate::CopyChange::Has`]).
    ability: Option<crate::Ability>,
    /// Of a meld card, the names of the other card of its pair and of the combined back face
    /// they meld into ([`crate::definition::Shape::Meld`]).
    meld: Option<(&'static str, &'static str)>,
    /// Whether another face of the card has craft, so that "the cards exiled with this" are "the
    /// exiled cards used to craft it" (see CR 702.167c).
    crafted: bool,
    /// The name of the face, for a trigger that names it: "transforms into Moonrage Brute".
    name: String,
}

/// What "enchanted" or "equipped" names.
#[derive(Clone, Copy)]
enum Attached {
    /// An Aura: "enchanted creature", "enchanted artifact", or "enchanted permanent" when it
    /// may enchant more than one card type
    /// ([CR 303.4b](https://yawgatog.com/resources/magic-rules/#R3034b)). `noun` is the card
    /// type its enchant ability names, or "permanent".
    Aura {
        noun: &'static str,
        /// It enchants a card in a graveyard: "enchanted creature card", where an instruction
        /// moves that card.
        card: bool,
    },
    /// An Equipment: "equipped creature"
    /// ([CR 301.5a](https://yawgatog.com/resources/magic-rules/#R3015a)).
    Equipment,
    /// A Fortification: "fortified land" (see CR 301.6).
    Fortification,
    Neither,
}

/// The card type `filter`, what an Aura may enchant, asks for: on its own, or with what else it
/// asks for, as "creature you control" does.
fn enchanted_type(filter: crate::Filter) -> Option<Types> {
    let parts = if let crate::Filter::All(parts) = filter {
        parts
    } else {
        &[filter]
    };
    parts.iter().find_map(|part| {
        if let crate::Filter::Types(types) = part {
            Some(*types)
        } else {
            None
        }
    })
}

/// The basic land type `filter`, an Aura's enchant ability, asks for: "Forest" of "Enchant Forest you
/// control".
fn enchanted_basic(filter: crate::Filter) -> Option<&'static str> {
    if let crate::Filter::SubtypeWord(word) = filter {
        let name = word.read(&Words::NONE).name();
        ["Plains", "Island", "Swamp", "Mountain", "Forest"]
            .into_iter()
            .find(|&basic| basic == name)
    } else if let crate::Filter::All(parts) = filter {
        parts.iter().find_map(|&part| enchanted_basic(part))
    } else {
        None
    }
}

/// What an Aura calls what it enchants: the basic land type or the card type that `filter`, its
/// enchant ability, asks for, or "permanent".
fn enchanted_noun(filter: crate::Filter) -> &'static str {
    if let Some(basic) = enchanted_basic(filter) {
        return basic;
    }
    // "Enchant Equipment".
    if filter == crate::Filter::Subtype(Subtype::Equipment) {
        return "Equipment";
    }
    match enchanted_type(filter) {
        Some(Types::CREATURE) => "creature",
        Some(Types::LAND) => "land",
        Some(Types::ARTIFACT) => "artifact",
        Some(Types::ENCHANTMENT) => "enchantment",
        Some(Types::PLANESWALKER) => "planeswalker",
        _ => "permanent",
    }
}

impl Ctx {
    /// A rendering of an ability of `face`, named `name`.
    fn of_face(face: &'static Face, name: &str) -> Ctx {
        let this = self_reference(face, name);
        let subtypes = face.subtypes.read(&Words::NONE);
        // A card with bestow speaks of what it enchants as its bestowed Aura does.
        let bestow = face.has_bestow();
        // So does an enchantment whose own ability makes it an Aura.
        let becomes = face.becomes_aura_enchanting();
        let attached = if subtypes.contains(Subtype::Aura) || bestow || becomes.is_some() {
            let enchant = if bestow {
                crate::BESTOW_ENCHANT.targets().first()
            } else {
                becomes.or_else(|| face.enchant_spec())
            };
            let noun = enchant.map_or("permanent", |spec| enchanted_noun(spec.filter));
            let card = enchant.is_some_and(|spec| spec.kind == crate::TargetKind::GraveyardCard);
            Attached::Aura { noun, card }
        } else if subtypes.contains(Subtype::Equipment)
            || face.grants.iter().any(crate::Ability::is_equip)
        {
            // An ability given to artifacts with equip speaks of what they equip.
            Attached::Equipment
        } else if subtypes.contains(Subtype::Fortification) {
            Attached::Fortification
        } else {
            Attached::Neither
        };
        Ctx {
            face: Some(face),
            name: name.to_owned(),
            this,
            attached,
            ..Ctx::bare(AbilityKind::Static)
        }
    }

    /// Notes what the card's other faces say that this face's text names.
    fn of_card(&mut self, def: &crate::CardDef) {
        self.meld = def.shape.meld_pair();
        self.crafted =
            (def.faces.iter()).any(|face| face.abilities.iter().any(crate::Ability::is_craft));
    }

    /// A rendering of an ability with no face to read: it refers to itself as "this spell"
    /// or "this permanent".
    #[allow(clippy::too_many_lines, reason = "one line per field")]
    fn bare(kind: AbilityKind) -> Ctx {
        Ctx {
            face: None,
            granted_to_any_permanent: false,
            this: match kind {
                AbilityKind::Spell => "this spell".to_owned(),
                AbilityKind::Activated
                | AbilityKind::Mana
                | AbilityKind::Triggered
                | AbilityKind::Static
                | AbilityKind::Replacement
                | AbilityKind::ManaChange => "this permanent".to_owned(),
            },
            attached: Attached::Neither,
            targets: &[],
            mentioned: Vec::new(),
            named_condition_target: None,
            trigger: None,
            subject: None,
            may: false,
            continued: false,
            wording: None,
            instead: None,
            recorded: None,
            joins_written: 0,
            named_objects: std::cell::RefCell::default(),
            group: None,
            plural: false,
            those_yours: false,
            chosen_among: None,
            each: None,
            this_is_it: false,
            still_land_follows: false,
            it_next: std::cell::Cell::default(),
            this_named: std::cell::Cell::default(),
            by_kind: false,
            dealing: false,
            chose_type: false,
            chose: None,
            that_creature: std::cell::Cell::default(),
            excluding: false,
            discarded: None,
            taken_this_way: false,
            milled_this_way: false,
            carried_milled: false,
            carried_cast_spell: false,
            those_named: None,
            revealed_card: false,
            looked_library: None,
            nested: 0,
            endless: false,
            tapped_for_each: false,
            amassed: false,
            exiled_one: false,
            linked_this_way: false,
            carried_tokens_plural: None,
            carried_exiled: false,
            carried_left_out: None,
            carried_the_tokens: false,
            put_from_hand: None,
            bolstered: false,
            put_from_your_hand: false,
            drew_this_way: false,
            done_this_way: None,
            asked_as_it_was: false,
            milled_theirs: false,
            said_buried: false,
            revealed_yours: false,
            sacrificers: None,
            unpaid: None,
            attached_said: None,
            paid_this_way: None,
            flipped_until_loss: false,
            paid_x: false,
            carried_x: false,
            result: None,
            carried_as: None,
            dealt_damage_this_way: false,
            fought: None,
            lost_this_way: None,
            destroyed_this_way: None,
            destroyed_target: None,
            excess_named: false,
            that_player: None,
            put_for_colors: None,
            exiled_this_way: None,
            counted_exile: None,
            returned_this_way: None,
            shuffled_this_way: None,
            other_subject: false,
            state_you: false,
            after_if_you_do: false,
            in_graveyard: false,
            words: Words::NONE,
            x: None,
            zone_shown: false,
            x_is: None,
            where_x: false,
            mana_totaled: false,
            lasts_turn: None,
            recipient_first: false,
            defender_named: false,
            reflexive_defending_player: false,
            sacrificed: None,
            discard_not_yours: false,
            hand_discarder: None,
            sacrificed_this: false,
            carried_sacrificed: None,
            ability: None,
            meld: None,
            crafted: false,
            name: String::new(),
        }
    }

    /// The same object, starting a new ability with these targets and this trigger.
    fn begin(&mut self, targets: &'static [TargetSpec], trigger: Option<&'static Trigger>) {
        self.targets = targets;
        self.mentioned = vec![false; targets.len()];
        self.trigger = trigger;
        self.subject = None;
        self.may = false;
        self.continued = false;
        self.group = None;
        self.plural = false;
        self.those_yours = false;
        self.chosen_among = None;
        self.each = None;
        self.this_is_it = false;
        self.it_next.set(false);
        self.this_named.set(false);
        self.by_kind = false;
        self.dealing = false;
        self.chose_type = false;
        self.chose = None;
        self.that_creature.take();
        self.discarded = None;
        self.discard_not_yours = false;
        self.hand_discarder = None;
        self.taken_this_way = false;
        self.milled_this_way = false;
        self.carried_milled = false;
        self.bolstered = false;
        self.those_named = None;
        self.revealed_card = false;
        self.amassed = false;
        self.exiled_one = false;
        self.linked_this_way = false;
        self.drew_this_way = false;
        self.done_this_way = None;
        self.milled_theirs = false;
        self.said_buried = false;
        self.revealed_yours = false;
        self.sacrificers = None;
        self.unpaid = None;
        self.paid_this_way = None;
        self.paid_x = false;
        self.dealt_damage_this_way = false;
        self.fought = None;
        self.lost_this_way = None;
        self.destroyed_this_way = None;
        self.destroyed_target = None;
        self.excess_named = false;
        self.put_for_colors = None;
        self.exiled_this_way = None;
        self.counted_exile = None;
        self.returned_this_way = None;
        self.shuffled_this_way = None;
        self.other_subject = false;
        self.state_you = false;
    }
}

/// How an ability that a spell grants to a creature calls the creature that has it.
const THIS_CREATURE: &str = "this creature";

/// How an object refers to itself (CR 201.5): an instant or sorcery and a legendary object
/// by name, the latter by the part before its comma ("Adeline") or a planeswalker's
/// subtype when it is their first name, but not of two in one name ("Wrenn and Six"). Other permanents use "this" and a subtype such as
/// Saga or Siege, their card type, or "this permanent" when they have several types. A Planet
/// is "this land": only the reminder text of station says "this Planet".
fn self_reference(face: &Face, name: &str) -> String {
    if face.is_instant_or_sorcery() {
        return name.to_owned();
    }
    if face.supertypes.contains(Supertypes::LEGENDARY) {
        let name = name.split(',').next().unwrap_or(name);
        if face.types.contains(Types::PLANESWALKER)
            && let Some((first, rest)) = name.split_once(' ')
            && !rest.starts_with("and ")
            && face
                .subtypes
                .read(&Words::NONE)
                .iter()
                .any(|subtype| subtype.name() == first)
        {
            return first.to_owned();
        }
        return name.to_owned();
    }
    for (subtype, noun) in [
        (Subtype::Aura, "Aura"),
        (Subtype::Equipment, "Equipment"),
        (Subtype::Fortification, "Fortification"),
        (Subtype::Vehicle, "Vehicle"),
        (Subtype::Spacecraft, "Spacecraft"),
        (Subtype::Case, "Case"),
        (Subtype::Class, "Class"),
        (Subtype::Saga, "Saga"),
        (Subtype::Siege, "Siege"),
    ] {
        if face.subtypes.read(&Words::NONE).contains(subtype) {
            return format!("this {noun}");
        }
    }
    let permanent = face.types.minus(Types::KINDRED);
    if permanent.contains(Types::CREATURE) && !permanent.contains(Types::ENCHANTMENT) {
        return "this creature".to_owned();
    }
    match words::types(permanent).as_slice() {
        [only] => format!("this {only}"),
        _ => "this permanent".to_owned(),
    }
}
