//! The definition check: what a definition can say that no game could carry out, refused as
//! the definition compiles.
//!
//! Every type of the vocabulary is plain data, so a card file can write an effect that names
//! a target its ability does not have, or asks whether a cost was paid that its face does not
//! offer. The interpreter would do nothing with it, silently, or fail when the card is first
//! played. [`CardDef::check`] walks a definition for each such mistake ([`Malformed`]).
//! [`card`](crate::card) and [`card_with_shape`](crate::card_with_shape) run it, so in a `static`
//! one is a compile error. [`Face::card`] does not, because interpreting the check for every card
//! made each build slower: Clippy runs it for each card of a set crate
//! ([`CardDef::assert_well_formed`]), and a landing that changes this crate or a card runs it,
//! compiled, for every card and token (`vellum_cards::card_check::definitions`).
//!
//! The check walks a definition on its own instead of through [`CardDef::walk`], whose
//! visitor is a closure that a `const fn` cannot call. Both read an instruction's
//! expressions through [`Effect::operands`] and the instructions it holds through
//! `Effect::branches`, so a new vocabulary entry is described once for both.

use crate::ability::{Ability, Behavior};
use crate::continuous::{LayerSpec, Modification, Rewrite};
use crate::cost::{Cost, CostAction, CostPart};
use crate::definition::{CardDef, Face, FaceUse, Shape};
use crate::effect::{Amount, Branches, Condition, CopyChange, Effect, Objects};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::SpecIx;
use crate::target::TargetKind;

mod anchors;
mod ante;
mod attach;
mod attack_costs;
mod attacked_opponents;
mod banded;
mod blocked_by;
mod casting;
mod choices;
mod chosen_costs;
mod coin_flips;
mod compared_attackers;
mod costs;
mod scope;
mod search;
use costs::{cast_terms, face_generic_x, generic_x, no_mana, valid_rule};
mod counters;
mod craft;
mod created;
mod departed;
mod dice;
mod distinct;
mod disturb;
mod doors;
mod durations;
mod elsewhere;
mod haunt;
pub use distinct::MOST_LINKED;
mod attacked_by;
mod everywhere;
mod exile_grants;
mod expressions;
mod flanking;
mod given_evoke;
mod history;
mod instruction;
mod lasting_replacement;
mod left;
mod look_places;
mod loyalty;
mod malformed;
mod modes;
mod modifications;
mod movement;
mod next_enter;
mod one_at_a_time;
mod one_of;
mod players;
mod players_who;
mod prevention;
mod prevention_tokens;
mod random_opponent;
mod regeneration;
pub(crate) use prevention::{
    deals_to_spells_target, delays_prevented_damage, exiles_prevented_cards, gains_prevented_life,
    puts_prevented_counters,
};
pub(crate) use prevention_tokens::creates_prevented_tokens;
mod protections;
mod recover;
mod replacement;
mod rooms;
mod siege;
mod snow;
mod sources;
mod spell_costs;
mod suspend;
mod target_amounts;
mod target_and_creatures;
mod targets_filter;
mod this_turn;
mod those;
mod trigger;
mod trigger_keyword;
mod triggering_power;
use everywhere::admits_everywhere;
pub use malformed::Malformed;
use movement::Moved;
use rooms::check_rooms;
use those::Those;

type Checked = Result<(), Malformed>;

/// Both, the first failure first. `?` is not for a `const fn`.
const fn both(first: Checked, second: Checked) -> Checked {
    match first {
        Ok(()) => second,
        Err(malformed) => Err(malformed),
    }
}

impl CardDef {
    /// Whether every face says only what a game can carry out.
    ///
    /// # Errors
    ///
    /// The first mistake found ([`Malformed`]).
    pub const fn check(&self) -> Checked {
        // A prototype card's definition supplies its prototyped face after its one printed
        // face ([`Face::prototyped`]), and a card with bestow its bestowed face
        // ([`Face::bestowed`]).
        let single = matches!(self.shape, Shape::Single) && !self.faces.is_empty();
        let prototype = single && self.faces[0].has_prototype();
        let bestow = single && self.faces[0].has_bestow();
        let expected = self.shape.characteristics_count() + prototype as usize + bestow as usize;
        if self.faces.len() != expected {
            return Err(match expected {
                1 => Malformed::ExpectedOneFace,
                2 => Malformed::ExpectedTwoFaces,
                4 => Malformed::ExpectedDoors,
                _ => Malformed::ExpectedFusedFace,
            });
        }
        if let Err(malformed) = both(
            doors::card(self),
            both(
                prevention::card(self),
                both(one_of::card(self), disturb::card(self)),
            ),
        ) {
            return Err(malformed);
        }
        let mut i = 0;
        while i < self.faces.len() {
            let face = &self.faces[i];
            let expected_use = if prototype && i == 1 {
                FaceUse::Prototype
            } else if bestow && i == 1 {
                FaceUse::Bestowed
            } else if matches!(self.shape, Shape::Room) && i >= 2 {
                FaceUse::Doors
            } else if i == 2 {
                FaceUse::Fused
            } else {
                FaceUse::of(self.shape, i == 0)
            };
            let expected_adventure = i == 0 && matches!(self.shape, Shape::Adventure);
            if face.use_of_face as u8 != expected_use as u8
                || face.has_adventure != expected_adventure
            {
                return Err(Malformed::FaceUse);
            }
            // A designation's and a dungeon's own abilities have no source object (CR 309.4c);
            // abilities in `face.grants` are granted to permanents, which do have a source.
            let has_source = !matches!(self.shape, Shape::Designation(_) | Shape::Inherent)
                && face.types.0 & crate::Types::DUNGEON.0 == 0;
            let abilities = both(
                both(
                    casting::check_casting(face),
                    both(face_generic_x(face), snow::face(face)),
                ),
                check_abilities(face, face.abilities, Source::of_ability(has_source), false),
            );
            let grants = both(
                check_abilities(face, face.grants, Source::Object, true),
                both(check_excepts(face), check_granted_riders(face.grants)),
            );
            let rules = both(
                casting::conditions(face, has_source),
                both(flanking::face(face), given_evoke::face(face)),
            );
            let keywords = both(
                both(suspend::face(face), craft::face(face)),
                both(siege::face(face), anchors::face(face)),
            );
            if let Err(malformed) = both(both(abilities, grants), both(rules, keywords)) {
                return Err(malformed);
            }
            i += 1;
        }
        Ok(())
    }
}

/// Whether `face` lists an exception at `ix` that has no condition of its own.
const fn unconditional_exception(face: &Face, ix: crate::index::ExceptIx) -> bool {
    if !replacement::plain_exception(face, ix) {
        return false;
    }
    let changes = face.excepts[ix.index()].0;
    let mut i = 0;
    while i < changes.len() {
        if matches!(changes[i], CopyChange::IfNotCreature(_)) {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether each copy exception of `face` that gives an ability names one the face lists in
/// [`Face::grants`] ([`CopyChange::Has`]), and whether each condition names another plain
/// exception of the face ([`CopyChange::IfNotCreature`]).
const fn check_excepts(face: &Face) -> Checked {
    let mut i = 0;
    while i < face.excepts.len() {
        let changes = face.excepts[i].0;
        let mut j = 0;
        while j < changes.len() {
            if let CopyChange::Has(ix) = changes[j]
                && ix.index() >= face.grants.len()
            {
                return Err(Malformed::Copy);
            }
            if let CopyChange::IfNotCreature(then) = changes[j]
                && !unconditional_exception(face, then)
            {
                return Err(Malformed::Copy);
            }
            j += 1;
        }
        i += 1;
    }
    Ok(())
}

/// The rules read the number of the spell alone, as it becomes a permanent.
const fn counted_rider(restriction: &crate::ManaRestriction) -> Checked {
    if let Some(crate::Rider::EntersWithCountersBy { amount, .. }) = restriction.rider
        && !matches!(
            amount,
            crate::Amount::CastsOfCommander(crate::Objects::This)
        )
    {
        return Err(Malformed::NotYet(
            "Rider::EntersWithCountersBy of anything but Amount::CastsOfCommander of the spell",
        ));
    }
    Ok(())
}

const fn check_abilities(
    face: &Face,
    abilities: &[Ability],
    source: Source,
    granted: bool,
) -> Checked {
    if let Err(malformed) = both(check_rooms(face, abilities), choices::revealed(abilities)) {
        return Err(malformed);
    }
    let mut i = 0;
    while i < abilities.len() {
        let scope = Scope {
            face,
            ability: &abilities[i],
            for_a_player: abilities[i].replaces_draws(),
            for_an_object: false,
            for_a_recipient: false,
            of_each_attacker: false,
            in_saved_count: false,
            by_mode_chooser: false,
            vote_options: 0,
            voted_for: crate::effect::VotedFor::Nothing,
            part: Part::Whole,
            granted,
            source: if abilities[i].room_of().is_none() {
                source
            } else {
                Source::None
            },
            moved: Moved::NONE,
            those: Those::Other,
            nothing_ran: false,
        };
        if let Err(malformed) = both(
            both(
                scope.ability(),
                both(
                    coin_flips::ability(&abilities[i]),
                    dice::ability(&abilities[i]),
                ),
            ),
            both(
                distinct::ability(&abilities[i]),
                distinct::kicked_targets(face, &abilities[i]),
            ),
        ) {
            return Err(malformed);
        }
        if let Err(malformed) = haunt::check_trigger(face, &abilities[i]) {
            return Err(malformed);
        }
        // "The player who cast [this spell]" is known only of an ability that a spell grants.
        if !granted
            && let Some(trigger) = abilities[i].trigger()
            && trigger.is_about_the_caster()
        {
            return Err(Malformed::ThatPlayer);
        }
        // An equip ability names at most one quality its line can say (see CR 702.6c).
        if abilities[i].equip_qualities().is_some() && !abilities[i].is_equip() {
            return Err(Malformed::EquipQuality);
        }
        // What a card played from a graveyard gains are abilities among the face's grants.
        if let Some(play) = abilities[i].graveyard_play()
            && !grants_of(face, play.changed)
        {
            return Err(Malformed::Grant);
        }
        // Unearth names its delayed exile by index, which must be unearth's own.
        // One given to cards names an ability of the face that gives it.
        if let Some(exile) = abilities[i].unearth_exile_index()
            && !(exile.index() < face.abilities.len()
                && face.abilities[exile.index()].is_unearth_exile())
        {
            return Err(Malformed::Delayed);
        }
        // Exert, and a permanent that enters as a copy, name their linked "when you do"
        // ability by index, a reflexive one of the face.
        if let Some(linked) = abilities[i].when_you_do()
            && !is_reflexive(abilities, linked)
        {
            return Err(Malformed::Delayed);
        }
        if let Err(malformed) = check_spend(abilities, &abilities[i]) {
            return Err(malformed);
        }
        i += 1;
    }
    Ok(())
}

/// Checks what an ability's mana says about spending it.
const fn check_spend(abilities: &[Ability], ability: &Ability) -> Checked {
    let Some(restriction) = ability.spend() else {
        return Ok(());
    };
    // Mana that triggers an ability as it is spent names it by index too.
    if let Some(rider) = restriction.rider
        && let Some(triggered) = rider.triggers()
        && !is_reflexive(abilities, triggered)
    {
        return Err(Malformed::Delayed);
    }
    if let Err(malformed) = both(
        costs::rides_this_turn(restriction),
        counted_rider(restriction),
    ) {
        return Err(malformed);
    }
    if let Some(sources) = restriction.also.ability_sources()
        && !source_reads_chosen_directly(*sources)
    {
        return Err(Malformed::ChosenSource);
    }
    Ok(())
}

/// Whether each of `modifications` gives an ability among `face`'s grants.
const fn grants_of(face: &Face, modifications: &[crate::Modification]) -> bool {
    let mut i = 0;
    while i < modifications.len() {
        if !matches!(modifications[i], crate::Modification::Grant(ix)
            if ix.index() < face.grants.len())
        {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether a filter on the sources of the abilities some mana pays for reads no chosen value but
/// as a part of a [`crate::Filter::All`] itself: a payment asks the other parts once, of the
/// source, and the chosen value of each mana it would spend.
const fn source_reads_chosen_directly(filter: crate::Filter) -> bool {
    if !filter.reads_chosen() {
        return true;
    }
    let crate::Filter::All(parts) = filter else {
        return false;
    };
    let mut i = 0;
    while i < parts.len() {
        if !matches!(parts[i], crate::Filter::Chosen(_)) && parts[i].reads_chosen() {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether no ability of `grants` makes mana that triggers an ability as it is spent
/// or as a spell is cast with it ([`crate::Rider::triggers`]):
/// that names one of the abilities of the card whose permanent makes the mana, which is another card's for a granted ability.
const fn check_granted_riders(grants: &[Ability]) -> Checked {
    let mut i = 0;
    while i < grants.len() {
        if let Some(restriction) = grants[i].spend()
            && let Some(rider) = restriction.rider
            && rider.triggers().is_some()
        {
            return Err(Malformed::Delayed);
        }
        i += 1;
    }
    Ok(())
}

/// Whether the ability at `ix` of `abilities` is one written with [`crate::Trigger::REFLEXIVE`],
/// which triggers only as another of them says.
const fn is_reflexive(abilities: &[Ability], ix: crate::AbilityIx) -> bool {
    ix.index() < abilities.len()
        && matches!(
            abilities[ix.index()].trigger(),
            Some(t) if t.delayed && matches!(t.event, crate::TriggerEvent::Reflexive)
        )
}

/// Checks every own ability on every face of `emblem`, whose source is the emblem: an object in
/// the command zone, which can deal damage but does nothing else a permanent does
/// ([`Malformed::NeedsSource`]). Its `face.grants` are granted to permanents, and are already
/// checked by `emblem.check()`.
const fn check_emblem(emblem: &CardDef) -> Checked {
    let mut i = 0;
    while i < emblem.faces.len() {
        let face = &emblem.faces[i];
        if let Err(malformed) = check_abilities(face, face.abilities, Source::Emblem, false) {
            return Err(malformed);
        }
        i += 1;
    }
    Ok(())
}

/// What a condition can know about the object it belongs to.
#[derive(Clone, Copy)]
enum Source {
    /// Dungeon rooms and designations have no source object.
    None,
    Object,
    /// An emblem in the command zone (see
    /// [CR 114.1](https://yawgatog.com/resources/magic-rules/#R1141)): an object with no
    /// characteristics but its abilities.
    Emblem,
    /// The proposed spell has no targets, payments or battlefield state yet.
    ProposedSpell,
}

impl Source {
    const fn of_ability(has_source: bool) -> Self {
        if has_source { Self::Object } else { Self::None }
    }
}

/// Which part of an ability is checked.
#[derive(Clone, Copy)]
enum Part {
    /// Its condition ([`crate::Ability::condition`]), which a static ability alone reads for the
    /// player its creature attacks.
    Condition,
    /// The filters of its targets ([`crate::Ability::targets`]), which alone an activated
    /// ability reads for the player its creature attacks.
    Targets,
    /// What its power or toughness is while its permanent attacks ([`Scope::defined_size`]), which
    /// counts for the player that permanent attacks.
    AttackingSize,
    /// Any part of it.
    Whole,
}

/// Where an expression is read: the ability it is part of, on its face.
#[derive(Clone, Copy)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each says independently what holds the instruction"
)]
struct Scope<'a> {
    face: &'a Face,
    ability: &'a Ability,
    /// Within an [`Effect::ForEachPlayer`].
    for_a_player: bool,
    /// Within an [`Effect::ForEachObject`].
    for_an_object: bool,
    /// Whether the amount being read is read for each recipient of
    /// [`crate::DamageInstruction::DealDamageToEach`].
    for_a_recipient: bool,
    /// Within a modification of attacking creatures by a resolving effect, which reads
    /// [`crate::Players::DefendingPlayer`] for each creature it applies to (CR 508.5).
    of_each_attacker: bool,
    /// Within the body of an [`Effect::WithSavedCount`], which reads its number.
    in_saved_count: bool,
    /// Within a mode of a spell that an opponent chooses ([`crate::Ability::opponent_chooses_mode`]),
    /// which reads [`crate::Players::ModeChooser`].
    by_mode_chooser: bool,
    /// Within what a [`crate::ChoiceEffect::Vote`] does with its votes, how many options it has.
    vote_options: usize,
    /// Within what a secret vote for players or creatures does with its votes, which it is.
    voted_for: crate::effect::VotedFor,
    part: Part,
    /// Whether it is one of the abilities the face grants ([`Face::grants`]).
    granted: bool,
    source: Source,
    /// What the instructions before this one may have moved.
    moved: Moved,
    /// What the instruction before did to [`crate::Objects::Those`].
    those: Those,
    /// Whether no instruction of a triggered ability has run yet, so there is nothing for
    /// [`crate::Amount::ThatMany`] to count.
    nothing_ran: bool,
}

impl Scope<'_> {
    const fn casting(self) -> bool {
        matches!(self.source, Source::ProposedSpell)
    }

    /// Whether this is a granted "Whenever this creature attacks", "Whenever this creature deals
    /// combat damage to a player" or "At the beginning of your end step", whose trigger has no other
    /// object to keep than the permanent that granted it: the creature is "this creature", the
    /// player is kept apart, and a step is about no object.
    const fn keeps_granter(self) -> bool {
        self.granted
            && matches!(
                self.ability.trigger(),
                Some(
                    crate::Trigger {
                        subject: crate::Subject::This,
                        event: crate::TriggerEvent::Attacks
                            | crate::TriggerEvent::DealsDamage {
                                to: crate::DealtTo::Player
                                    | crate::DealtTo::PlayerOrPlaneswalker
                                    | crate::DealtTo::PlayerOrBattle,
                                ..
                            },
                        ..
                    } | crate::Trigger {
                        event: crate::TriggerEvent::Step(_),
                        ..
                    }
                )
            )
    }
}

#[cfg(test)]
mod tests;
