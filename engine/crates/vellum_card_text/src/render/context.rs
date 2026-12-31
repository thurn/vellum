//! How a [`Ctx`] begins, for a face, for a card or for an ability by itself, and what the text calls
//! the object it is on ([CR 201.5](https://yawgatog.com/resources/magic-rules/#R2015)).

use super::{Attached, Ctx, enchanted_noun, words};
use crate::ability::AbilityKind;
use crate::characteristics::{Subtype, Supertypes, Types};
use crate::definition::Face;
use crate::target::TargetSpec;
use crate::trigger::Trigger;
use crate::words::Words;

impl Ctx {
    /// A rendering of an ability of `face`, named `name`.
    pub(super) fn of_face(face: &'static Face, name: &str) -> Ctx {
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
    pub(super) fn of_card(&mut self, def: &crate::CardDef) {
        self.meld = def.shape.meld_pair();
        self.crafted =
            (def.faces.iter()).any(|face| face.abilities.iter().any(crate::Ability::is_craft));
    }

    /// A rendering of an ability with no face to read: it refers to itself as "this spell"
    /// or "this permanent".
    #[allow(clippy::too_many_lines, reason = "one line per field")]
    pub(super) fn bare(kind: AbilityKind) -> Ctx {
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
            chosen_by_value: false,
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
            counted: None,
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
            goaded_this_way: false,
            fought: None,
            lost_this_way: None,
            destroyed_this_way: None,
            destroyed_target: None,
            excess_named: false,
            that_player: None,
            put_for_colors: None,
            exiled_this_way: None,
            exiled_every: None,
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
            said_x: None,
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
    pub(super) fn begin(
        &mut self,
        targets: &'static [TargetSpec],
        trigger: Option<&'static Trigger>,
    ) {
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
        self.chosen_by_value = false;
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
        self.counted = None;
        self.milled_theirs = false;
        self.said_buried = false;
        self.revealed_yours = false;
        self.sacrificers = None;
        self.unpaid = None;
        self.paid_this_way = None;
        self.paid_x = false;
        self.dealt_damage_this_way = false;
        self.goaded_this_way = false;
        self.fought = None;
        self.lost_this_way = None;
        self.destroyed_this_way = None;
        self.destroyed_target = None;
        self.excess_named = false;
        self.put_for_colors = None;
        self.exiled_this_way = None;
        self.exiled_every = None;
        self.counted_exile = None;
        self.returned_this_way = None;
        self.shuffled_this_way = None;
        self.other_subject = false;
        self.state_you = false;
    }
}

/// How an ability that a spell grants to a creature calls the creature that has it.
pub(super) const THIS_CREATURE: &str = "this creature";

/// How an object refers to itself (CR 201.5): an instant or sorcery and a legendary object
/// by name, the latter by the part before its comma ("Adeline") or a planeswalker's
/// subtype when it is their first name, but not of two in one name ("Wrenn and Six"). Other permanents use "this" and a subtype such as
/// Saga or Siege, their card type, or "this permanent" when they have several types. A Planet
/// is "this land": only the reminder text of station says "this Planet".
pub(super) fn self_reference(face: &Face, name: &str) -> String {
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
