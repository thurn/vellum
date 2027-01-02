//! Power and toughness set by copy effects on the battlefield or by abilities in other zones.

use vellum_card::{Modification, StickerKind};
use vellum_engine::card::Types;
use vellum_engine::{GameTable, Layout, Observation, Zone};

use super::PowerToughness;
use super::build::name;

/// The power and toughness of a visible creature card in a hand, graveyard, exile, or on
/// the stack, when an ability of that card sets them there. Characteristic-defining abilities
/// apply in all zones ([CR 604.3](https://yawgatog.com/resources/magic-rules/#R6043)):
/// "Characteristic-defining abilities function in all zones." A power and toughness sticker sets
/// them in these zones too ([CR 123.8](https://yawgatog.com/resources/magic-rules/#R1238)): "A power
/// and toughness sticker on a creature or on a creature or Vehicle card in a zone other than the
/// battlefield sets that object’s power and toughness to the values printed on that sticker". The
/// face already draws printed numbers, and hidden cards have no numbers in the view.
fn of<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> Option<PowerToughness> {
    let o = obs.object(slot);
    if !matches!(
        o.zone(),
        Zone::Graveyard | Zone::Stack | Zone::Exile | Zone::Hand
    ) || o.face().is_face_down()
    {
        return None;
    }
    name(t, obs, slot)?;
    let stickered = obs
        .shown()
        .is_stickered(slot, Some(StickerKind::PowerToughness));
    if !(stickered || defines(t, obs, slot))
        || !obs.shown().types(t, slot).contains(Types::CREATURE)
    {
        return None;
    }
    Some(PowerToughness {
        power: vellum_engine::Number::to_i64(obs.shown().power(t, slot)),
        toughness: vellum_engine::Number::to_i64(obs.shown().toughness(t, slot)),
    })
}

/// Whether the viewer knows the card in `slot` and an ability of the face that is up defines
/// its power, its toughness or both, as the card table admits one ("power is equal to ...",
/// "toughness is equal to ..."). Only such a card has numbers off the battlefield other than
/// the ones it prints.
pub(super) fn defines<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> bool {
    let Some(card) = obs.card(slot) else {
        return false;
    };
    let face = t.def(card).face(obs.object(slot).face());
    face.abilities.iter().any(|ability| {
        ability.layer().is_some_and(|spec| {
            (spec.modifications.iter()).any(|m| {
                matches!(m, Modification::DefinePt { .. })
                    || (spec.is_off_battlefield_self_static()
                        && matches!(m, Modification::SetBasePt(..)))
            })
        })
    })
}

/// The power and toughness the view tells of the object in `slot`: `permanent`'s, the numbers
/// of a creature on the battlefield after continuous effects, or else what [`of`] says.
pub(super) fn shown<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    permanent: Option<(i64, i64)>,
) -> Option<PowerToughness> {
    match permanent {
        Some((power, toughness)) => Some(PowerToughness { power, toughness }),
        None => of(t, obs, slot),
    }
}

/// The numbers that replace printed power and toughness for a face-up copy ([CR 707.9b]).
/// "The final set of values for that characteristic becomes part of the copiable values of the copy."
/// Also those of a face-down permanent that is no 2/2, which the effect that put it onto the
/// battlefield lists (see CR 708.2).
///
/// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
pub(super) fn copy<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<[i8; 2]> {
    let object = obs.object(slot);
    if !object.on_battlefield() {
        return None;
    }
    if object.face().is_face_down() {
        // Every face-down face is public, whichever card it hides.
        let face = vellum_engine::card::FACE_DOWN_COPY.face(object.face());
        return (face.power.zip(face.toughness))
            .filter(|&numbers| numbers != (2, 2))
            .map(<[i8; 2]>::from);
    }
    let (power, toughness) = obs.copiable(slot)?.excepted_pt(t)?;
    Some([
        vellum_engine::SignedNumber::to_i8_saturating(power),
        vellum_engine::SignedNumber::to_i8_saturating(toughness),
    ])
}

/// The type line of a face-down permanent that the effect listed a subtype for: "Artifact Creature
/// — Cyberman", or "Land — Forest". Every face-down face is public, whichever card it hides.
pub(super) fn face_down_type<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> Option<String> {
    let object = obs.object(slot);
    if !object.on_battlefield() || !object.face().is_face_down() {
        return None;
    }
    let face = vellum_engine::card::FACE_DOWN_COPY.face(object.face());
    let subtypes = face.subtypes.read(&vellum_card::Words::NONE);
    (subtypes.iter().next().is_some()).then(|| {
        super::rules_text::effective_type_line(face.supertypes, face.types, subtypes.iter())
    })
}

/// The rules text of a face-down permanent that the effect listed abilities for
/// ([`vellum_card::FACE_DOWN_SPECS`]). It says nothing of the card that it hides.
pub(super) fn face_down_rules<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> Option<String> {
    let object = obs.object(slot);
    let spec = (object.on_battlefield()).then(|| object.face().down_spec_index())??;
    Some(vellum_card_text::render_face(
        &vellum_card::FACE_DOWN_SPEC_CARDS[spec],
        vellum_card::FaceIx::FRONT,
    ))
}

/// The name a permanent has in place of its card's: the one an effect set
/// ([`vellum_card::Modification::SetName`]), as Honest Work names a creature Humble Merchant, or
/// a face-up copy's own ([`vellum_card::CopyChange::Name`]), as Superior Spider-Man keeps his.
pub(super) fn copy_name<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<String> {
    let object = obs.object(slot);
    // A name sticker changes the name of a card in any public zone, which a card exiled face down
    // does not show.
    let shown = obs.shown();
    let stickered =
        shown.is_stickered(slot, Some(vellum_card::StickerKind::Name)) && obs.card(slot).is_some();
    if !stickered && !matches!(object.zone(), Zone::Battlefield | Zone::Stack) {
        return None;
    }
    if stickered {
        return shown.stickered_name(t, slot).map(str::to_owned);
    }
    (obs.shown().name_set(t, slot))
        .or_else(|| obs.copiable(slot)?.excepted_name(t))
        .map(str::to_owned)
}
