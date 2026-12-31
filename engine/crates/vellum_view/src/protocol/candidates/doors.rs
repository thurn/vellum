//! The labels of the choices about the doors of a Room, and of the choice of one of several
//! instructions as an effect resolves.

use vellum_card::{ChoiceEffect, Effect};
use vellum_engine::card::{Door, Purpose};
use vellum_engine::{
    Decision, GameTable, Layout, Number as _, Observation, Opt, UnsignedNumber as _,
};
use vellum_messages::{Arg, Msg};
use vellum_protocol::protocol::{DoorSide, Side};

use super::super::build::side;
use super::super::face_name;
use super::super::{Candidate, ObjectId};
use super::{card_arg, card_label};

/// Unlocking the one door of a Room that can be unlocked.
pub(super) fn unlock(slot: ObjectId, door: DoorSide) -> (Msg, Candidate) {
    let label = Msg::prompt_candidate_unlock();
    (label, Candidate::Unlock { slot, door })
}

/// Locking a door of the Room called `room`.
pub(super) fn lock(slot: ObjectId, door: DoorSide, room: Arg) -> (Msg, Candidate) {
    let label = Msg::prompt_candidate_lock_door(room);
    (label, Candidate::Lock { slot, door })
}

/// What one of the instructions of "[do this] or [do that]" is called, by its place: the face a card
/// may return with, a direction, or the instruction's own words.
fn instruction_label<L: Layout>(t: &GameTable, obs: Observation<'_, L>, place: u8) -> Option<Msg> {
    if returned_either_face(t, obs).is_some() {
        return Some(match place {
            0 => Msg::prompt_candidate_return_face_up(),
            _ => Msg::prompt_candidate_return_face_down(),
        });
    }
    if let Some(left) = direction(t, obs, place) {
        return Some(if left {
            Msg::prompt_candidate_left()
        } else {
            Msg::prompt_candidate_right()
        });
    }
    instruction(t, obs, place).map(Msg::literal)
}

/// Whether an option for `purpose` is a die or what is done to one.
fn names_a_die(purpose: Purpose) -> bool {
    matches!(
        purpose,
        Purpose::IgnoreDie
            | Purpose::AdjustDie
            | Purpose::DieDirection
            | Purpose::RerollDice
            | Purpose::RerollStoredDice
    )
}

/// The die in `place` of those stored on the permanent `d` is about: its result, and its kind too
/// where that permanent has several kinds. None where `d` is about something else.
fn stored_die<L: Layout>(obs: Observation<'_, L>, d: &Decision<L>, place: L::Count) -> Option<Msg> {
    if d.prompt.purpose != Purpose::RerollStoredDice {
        return None;
    }
    let stored = obs.shown().stored_dice(d.about.min(|slot| slot)?);
    let &(sides, value) = stored.get(place.to_usize())?;
    Some(if stored.iter().all(|&(other, _)| other == sides) {
        Msg::prompt_die_result(value)
    } else {
        Msg::prompt_stored_die(i64::from(sides), value)
    })
}

/// What an option is called that only the whole decision `d` can name: a door of a Room, or
/// one of the instructions of "[do this] or [do that]".
pub(crate) fn choice_label<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    o: Opt<L>,
) -> Option<Msg> {
    match o {
        Opt::Unlock { slot, door } => {
            let half = face_name(t, obs, slot, door.face());
            if d.prompt.purpose == Purpose::Door {
                return Some(Msg::prompt_candidate_unlock_door(card_arg(half)));
            }
            special_action(d, slot, door).then(|| card_label(half))
        }
        Opt::Lock { slot, door } => {
            let half = face_name(t, obs, slot, door.face());
            Some(Msg::prompt_candidate_lock_door(card_arg(half)))
        }
        Opt::Number(n)
            if d.prompt.purpose == Purpose::Choose
                && (obs.resolving_ability(t))
                    .is_some_and(vellum_card::Ability::copies_one_entrant) =>
        {
            // "A copy of one of them", of one that has left the battlefield since.
            let info = *obs.resolving_entry()?.info()?;
            let place = n.to_usize().checked_sub(1)?;
            let (row, ..) = obs.shown().departed_entrants(info).nth(place)?;
            let name = row.copiable.name(t);
            // A face-down permanent had no name.
            Some(if name.is_empty() {
                Msg::prompt_candidate_previous_object(Arg::Number(n.to_i64()))
            } else {
                card_label(Some(name))
            })
        }
        Opt::Number(n)
            if d.prompt.purpose == Purpose::Choose
                && let Some(matching) = obs
                    .resolving_ability(t)
                    .and_then(vellum_card::Ability::copy_card_that_left_filter) =>
        {
            let entry = obs.resolving_entry()?;
            let info = *entry.info()?;
            let words = obs.shown().entry_words(entry);
            let place = n.to_usize().checked_sub(1)?;
            let card = obs
                .shown()
                .carried_printed_cards(info)
                .filter(|&card| {
                    vellum_engine::filter::matches_outside(
                        &matching,
                        t.def(card),
                        entry.controller(),
                        &words,
                        0,
                    )
                })
                .nth(place)?;
            Some(card_label(Some(t.def(card).name)))
        }
        Opt::Number(n) if d.prompt.purpose == Purpose::DamageSource => {
            // Only the old permanent's public name is safe. Its slot may now be a
            // different token or a card in a hidden zone.
            let s = obs.shown();
            let (_, departed) = s.damage_source_references(obs.resolving_entry());
            let name = n
                .to_usize()
                .checked_sub(1)
                .and_then(|index| departed.get(index))
                .and_then(|&object| s.last_known(object))
                .filter(|row| row.was_permanent())
                .map(|row| row.copiable.name(t))
                .filter(|name| !name.is_empty());
            let number = Arg::Number(n.to_i64());
            Some(match name {
                Some(card) => Msg::prompt_candidate_previous_source(card, number),
                None => Msg::prompt_candidate_previous_object(number),
            })
        }
        Opt::Number(option) if d.prompt.purpose == Purpose::ChooseSticker => {
            let option = vellum_engine::UnsignedNumber::to_u8_saturating(option);
            crate::prompt::wording::sticker_option(option, obs.shown().sheets(d.player))
        }
        // The full name the object would have, in the order of the places for the new words.
        Opt::Number(place) if d.prompt.purpose == Purpose::NamePosition => {
            let s = obs.shown();
            let object = s.object_ref(d.about.sole()?);
            let names = s.names_with_new_sticker(t, object);
            names
                .get(place.to_usize())
                .map(|name| card_label(Some(name)))
        }
        Opt::Number(place) if d.prompt.purpose == Purpose::ChooseLetter => {
            let place = vellum_engine::UnsignedNumber::to_u8_saturating(place);
            Some(Msg::prompt_letter_option(Purpose::letter(place)))
        }
        // Declining an optional instruction or an additional vote.
        Opt::Number(place) if names_a_die(d.prompt.purpose) => {
            stored_die(obs, d, place).or_else(|| super::worded_option(d, o))
        }
        Opt::Done if matches!(d.prompt.purpose, Purpose::OneOf | Purpose::Vote) => {
            Some(Msg::prompt_decline())
        }
        Opt::Number(place) if matches!(d.prompt.purpose, Purpose::OneOf | Purpose::Vote) => {
            one_of_label(t, obs, d, place)
        }
        _ => None,
    }
}

/// What one option of a "Choose One" prompt or of a vote is called: a spell with the damage it
/// dealt, where the instruction chooses among those, or else an instruction.
fn one_of_label<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    place: L::Count,
) -> Option<Msg> {
    if d.prompt.purpose == Purpose::OneOf
        && let Some((name, dealt)) = spell_with_damage(t, obs, place)
    {
        return Some(Msg::prompt_candidate_spell_damage(name, dealt));
    }
    let place = vellum_engine::UnsignedNumber::to_u8_saturating(place);
    instruction_label(t, obs, place)
}

/// The cards that the resolving ability asks whether to return face up or face down
/// ([`vellum_card::ChoiceEffect::ReturnEitherFace`]), if it asks that.
fn returned_either_face<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
) -> Option<vellum_card::Objects> {
    obs.resolving_ability(t)?.returned_either_face()
}

/// The player an option of "Choose left or right" names: the next one that way from the player
/// whose spell or ability asks.
pub(crate) fn direction_player<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    option: Opt<L>,
) -> Option<Side> {
    let Opt::Number(place) = option else {
        return None;
    };
    let left = direction(
        t,
        obs,
        vellum_engine::UnsignedNumber::to_u8_saturating(place),
    )?;
    let you = obs.resolving_entry()?.controller();
    Some(side(obs, obs.shown().seated_beside(you, left)?))
}

/// Whether the instruction at `place` of what is resolving goes to the left (`Some(false)`: to the
/// right), where the choice between its instructions is a choice of a direction: "Choose left or
/// right".
pub(crate) fn direction<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    place: u8,
) -> Option<bool> {
    let options = obs.resolving_entry()?.ability_in(t)?.one_of()?;
    match *options.get(usize::from(place))? {
        Effect::Choice(
            ChoiceEffect::ClaimFromNext { left, .. } | ChoiceEffect::RotateNonlands(left),
        ) => Some(left),
        _ => None,
    }
}

/// The spell at `place` among those cast this turn of which what is resolving deals half the damage
/// ([`vellum_card::ChoiceEffect::DealHalfOfSpellsDamage`]): its card's name, and the damage it has
/// dealt. Every player saw it cast, so the name is public wherever the card is now.
fn spell_with_damage<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    place: L::Count,
) -> Option<(&'static str, i64)> {
    let spells = obs.resolving_ability(t)?.halves_damage_of()?;
    let s = obs.shown();
    let (_, spell, card) = *s.spells_cast_as(t, spells).get(place.to_usize())?;
    Some((t.def(card).name, s.damage_dealt_by(spell).to_i64()))
}

/// What the chooser shows for option `o` of `d` where it asks whether to return an ability's own
/// card face up or face down: the card's name for face up, or that it is face down. A spell cast
/// earlier in the turn is shown as its card.
pub(crate) fn returned_face<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    o: Opt<L>,
) -> (Option<Box<str>>, bool) {
    let (Purpose::OneOf, Opt::Number(place)) = (d.prompt.purpose, o) else {
        return (None, false);
    };
    if let Some((name, _)) = spell_with_damage(t, obs, place) {
        return (Some(name.into()), false);
    }
    let Some(cards) = returned_either_face(t, obs) else {
        return (None, false);
    };
    if vellum_engine::UnsignedNumber::to_u8_saturating(place) != 0 {
        return (None, true);
    }
    let own = (cards == vellum_card::Objects::This).then(|| obs.resolving_entry());
    let name = own.flatten().map(|entry| t.def(entry.card()).name.into());
    (name, false)
}

/// Whether the special action is called by the name of the half: where the player can unlock
/// either door of the Room. Unlocking the only one is "Unlock".
fn special_action<L: Layout>(d: &Decision<L>, slot: L::Slot, door: Door) -> bool {
    let other = Opt::Unlock {
        slot,
        door: door.other(),
    };
    d.candidates.options().any(|option| option == other)
}

/// The face behind both alternatives of a villainous choice. If the source has left,
/// keep the printed instructions without showing a new object that reused its slot.
pub(crate) fn choice_source<L: Layout>(t: &GameTable, obs: Observation<'_, L>) -> Option<ObjectId> {
    let entry = obs.resolving_entry()?;
    let source = entry.source()?;
    (entry.ability_in(t)?.has_villainous_choice()
        && obs.shown().is_current(source)
        && obs.card(source.slot) == Some(entry.card()))
    .then(|| ObjectId::of(source.slot))
}

/// The instruction at `place` of the [`vellum_card::Effect::OneOf`], or the option at `place` of
/// the [`vellum_card::ChoiceEffect::ModifyOneOf`], the vote ([`vellum_card::Ability::vote_options`])
/// the [`vellum_card::ChoiceEffect::CollectOptions`] or the
/// [`vellum_card::ChoiceEffect::SecretBinary`], that the resolving spell or ability asks
/// about, as its card says it.
fn instruction<L: Layout>(t: &GameTable, obs: Observation<'_, L>, place: u8) -> Option<String> {
    let entry = obs.resolving_entry()?;
    let ability = entry.ability_in(t)?;
    let words = obs.shown().entry_words(entry);
    let (def, face) = (t.def(entry.card()), entry.face());
    if let Some(options) = ability.vote_options() {
        return Some(super::vote_option(options.get(usize::from(place))?));
    }
    // The option is the number itself.
    if ability.chooses_secret_numbers() || ability.dice_assignment().is_some() {
        return Some(place.to_string());
    }
    if let Some((_, _, options)) = ability.collected_options() {
        return Some(super::vote_option(options.get(usize::from(place))?));
    }
    if let Some(options) = ability.secret_options() {
        return Some(super::vote_option(options.get(usize::from(place))?));
    }
    if let Some(options) = ability.modify_one_of() {
        let option = options.get(usize::from(place))?;
        return Some(vellum_card_text::render_modify_option(
            def, face, ability, option, &words,
        ));
    }
    Some(vellum_card_text::render_instruction(
        def,
        face,
        ability,
        ability.one_of()?.get(usize::from(place))?,
        &words,
    ))
}
