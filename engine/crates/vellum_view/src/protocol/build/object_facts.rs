//! Single facts of an object's view: who owns it, what it chose, what it really is, and the
//! characteristics it shows.

use super::super::{SHARED_PILE_SIDE, Side};
use super::name;
use super::players::side;
use vellum_card::definition::Shape;
use vellum_engine::card::{AbilityKind, CastingKind, FaceIx, Keywords, Types};
use vellum_engine::chosen::ChosenValue;
use vellum_engine::state::CounterKind;
use vellum_engine::{GameTable, Layout, Observation, Zone};
use vellum_protocol::protocol::MadeMana;

/// The owner and controller of the object in `slot`, as the viewer sees them. A card in a
/// shared library or graveyard has no owner: its record names one fixed side for both.
pub(super) fn owner_and_controller<L: Layout>(
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> (Side, Side) {
    match obs.object(slot).owner() {
        Some(owner) if !obs.shown().in_shared_zone(slot) => {
            (side(obs, owner), side(obs, obs.controller(slot)))
        }
        _ => (SHARED_PILE_SIDE, SHARED_PILE_SIDE),
    }
}

/// Whether a face-up permanent is still counting down a paid impending cost.
pub(super) fn impending<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> bool {
    !obs.object(slot).face().is_face_down()
        && obs.memos(slot).paid(CastingKind::Impending)
        && vellum_engine::UnsignedNumber::to_u64(obs.counters(slot).get(CounterKind::Time)) > 0
}

/// Whether a visible permanent is showing the back face of a transforming double-faced card
/// ([CR 712.1]). Uses the observed face and card so hidden objects and modal double-faced cards
/// never report transformed.
///
/// [CR 712.1]: https://yawgatog.com/resources/magic-rules/#R7121
pub(super) fn is_transformed<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> bool {
    obs.object(slot).face() == FaceIx::BACK
        && obs
            .card(slot)
            .is_some_and(|card| t.def(card).shape == Shape::Transforming)
}

/// The names of what a permanent chose as it entered, in the order it chose: "Opponent, Another
/// card" for one that chose a player and a card name. None if it chose nothing.
pub(super) fn chosen_names<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    values: &[ChosenValue<L>],
) -> Option<String> {
    let names: Vec<String> = (values.iter())
        .map(|&value| chosen_name(t, obs, value))
        .collect();
    (!names.is_empty()).then(|| names.join(", "))
}

/// What a permanent chose as it entered, by name; a player by their side of the table.
pub(in crate::protocol) fn chosen_name<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    value: ChosenValue<L>,
) -> String {
    match value {
        ChosenValue::Player(seat) => side(obs, seat).label().to_owned(),
        ChosenValue::TwoPlayers(players) => {
            let labels: Vec<&str> = (players.in_seat_order())
                .map(|seat| side(obs, seat).label())
                .collect();
            labels.join(", ")
        }
        // "war: You, Opponent".
        ChosenValue::WordOf { word, players } => {
            let labels: Vec<&str> = (players.in_seat_order())
                .map(|seat| side(obs, seat).label())
                .collect();
            let word = ChosenValue::<L>::Anchor(word).name(t);
            format!("{word}: {}", labels.join(", "))
        }
        _ => value.name(t),
    }
}

/// Whether the card in `slot`, owned by the viewer's `owner` side, lies in the viewer's library
/// known to them and not to the opponent: a card of a private look, such as the top four cards
/// a loyalty ability lets its controller look at. A card in a library is in a hidden zone
/// ([CR 400.2](https://yawgatog.com/resources/magic-rules/#R4002)): "Library and hand are
/// hidden zones, even if all the cards in one such zone happen to be revealed."
pub(super) fn private<L: Layout>(obs: Observation<'_, L>, slot: L::Slot, owner: Side) -> bool {
    owner == Side::YOU
        && obs.object(slot).zone() == Zone::Library
        && obs.knows(slot)
        && obs
            .shown()
            .opponents_of(obs.viewer())
            .in_seat_order()
            .all(|opponent| !obs.shown().knows(opponent, slot))
}

/// The name of the card the permanent in `slot` really is, when a copy effect shows another
/// ([CR 707.2]).
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
pub(super) fn really<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<&'static str> {
    if !obs.knows(slot) || obs.object(slot).zone() != Zone::Battlefield {
        return None;
    }
    let card = t.def(obs.really(slot)?).face_name(FaceIx::FRONT);
    (Some(card) != name(t, obs, slot)).then_some(card)
}

/// Whether the face up of the object in `slot` has a mana ability ([CR 605.1a]): "An activated
/// ability is a mana ability if it meets all of the following criteria". A face-down permanent
/// has none, having no text ([CR 708.2a]): "a 2/2 face-down creature with no text, no name, no
/// subtypes, and no mana cost". False for an object the viewer does not know.
///
/// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
pub(super) fn has_mana_ability<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> bool {
    let face = obs.object(slot).face();
    !face.is_face_down()
        && obs.card(slot).is_some_and(|card| {
            t.def(card)
                .face(face)
                .abilities
                .iter()
                .any(|a| a.kind() == AbilityKind::Mana)
        })
}

/// An object's types, power, toughness and keywords as the view shows them.
#[derive(Clone, Copy)]
pub(super) struct Shown {
    pub(super) types: Types,
    pub(super) power: i64,
    pub(super) toughness: i64,
    pub(super) keywords: Keywords,
}

/// The characteristics of the permanent in `slot`: after continuous effects, or for a
/// phased-out permanent, which has no layer results, those printed on its face up, as it is
/// treated as though it does not exist ([CR 702.26b]): "a phased-out permanent is treated as
/// though it does not exist". A face-down spell uses its public face ([CR 708.2a]).
///
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
///
/// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
pub(super) fn characteristics<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<Shown> {
    let object = obs.object(slot);
    let face = if object.zone() == Zone::Battlefield {
        if !object.is_phased_out() {
            let d = obs.derived(slot);
            return Some(Shown {
                types: d.types,
                power: vellum_engine::Number::to_i64(d.power),
                toughness: vellum_engine::Number::to_i64(d.toughness),
                keywords: d.keywords,
            });
        }
        t.def(obs.card(slot)?).face(object.face())
    } else if object.zone() == Zone::Stack && object.face().is_face_down() {
        vellum_engine::card::FACE_DOWN_COPY.face(object.face())
    } else {
        return None;
    };
    Some(Shown {
        types: face.types,
        power: i64::from(face.power.unwrap_or(0)),
        toughness: i64::from(face.toughness.unwrap_or(0)),
        keywords: face.keywords,
    })
}

/// Whether the view says it is day or night: nothing until a card makes it either.
pub(super) fn day_night(state: vellum_engine::DayNight) -> Option<super::super::DayNight> {
    match state {
        vellum_engine::DayNight::Neither => None,
        vellum_engine::DayNight::Day => Some(super::super::DayNight::Day),
        vellum_engine::DayNight::Night => Some(super::super::DayNight::Night),
    }
}

/// The mana that the land in `slot` makes now, where an effect has changed it
/// ([`vellum_engine::changed_land_mana`]).
pub(super) fn makes_mana<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<MadeMana> {
    let kinds = vellum_engine::changed_land_mana(obs, t, slot)?;
    Some(MadeMana {
        symbols: super::super::rules_text::mana_symbols(kinds).collect(),
        ability: super::super::rules_text::intrinsic_mana_text(kinds),
    })
}
