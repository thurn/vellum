//! An activation as the protocol names it.

use vellum_engine::card::{AbilityKind, FaceAbility, FaceIx, ManaCost, ObjectAbility};
use vellum_engine::ids::SlotId;

use vellum_engine::{GameTable, Layout, Observation, Opt};
use vellum_messages::{Arg, Msg};

use super::super::costs::{cost_text, cycling_cost, total_loyalty};
use super::super::{WayKeyword, ability_order};
use super::{Candidate, ObjectId, candidate};

/// Activating ability `ability` of the object in `slot`.
pub(in crate::protocol) fn activate<S: SlotId>(slot: S, ability: ObjectAbility) -> Candidate {
    let (ability, granted, merged) = match ability {
        ObjectAbility::Own(i) => (i.get(), false, None),
        // Only a card that is no permanent has the second kind, and nothing else grants it an
        // ability.
        ObjectAbility::Granted(k) | ObjectAbility::CardGrant(k) => (k, true, None),
        ObjectAbility::Merged(place, i) => (i.get(), false, Some(place)),
        ObjectAbility::Lent(row, k) => (k, true, Some(row)),
    };
    Candidate::Activate {
        slot: ObjectId::of(slot),
        ability,
        granted,
        merged,
    }
}

/// [`CandidateView::nth`](super::CandidateView::nth).
pub(super) fn ability_nth<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    o: Opt<L>,
) -> Option<u8> {
    let (face, i) = match o {
        Opt::Activate {
            slot,
            ability: ObjectAbility::Own(i),
        } => (t.def(obs.card(slot)?).face(obs.object(slot).face()), i),
        Opt::Trigger(index) => {
            let trigger = obs.triggers()[Into::<usize>::into(index)];
            let Some(FaceAbility::Own(i)) = trigger.of.ability.face_ability() else {
                return None;
            };
            (t.def(trigger.of.card).face(trigger.of.face), i)
        }
        _ => return None,
    };
    Some(ability_order(face.abilities, i.get()).1)
}

/// The printed source of an ability the viewer knows. A grant names the granting
/// face, and a merged permanent exposes each card under it.
pub(in crate::protocol) fn face_ability<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: ObjectAbility,
) -> Option<(L::Card, FaceIx, FaceAbility)> {
    Some(match ability {
        ObjectAbility::Own(i) => (
            obs.card(slot)?,
            obs.object(slot).face(),
            FaceAbility::Own(i),
        ),
        ObjectAbility::Granted(k) => {
            let grant = obs.granted_ability(slot, k)?;
            let (face, index) = grant.printed(t);
            (grant.card, face, FaceAbility::Grant(index))
        }
        ObjectAbility::Merged(place, i) => {
            let (card, face) = obs.text_values(slot)?.merged_face(place)?;
            (card, face, FaceAbility::Own(i))
        }
        ObjectAbility::CardGrant(k) => {
            let grant = obs.card(slot).and(obs.shown().card_grant(t, slot, k))?;
            let (face, index) = grant.printed(t);
            (grant.card, face, FaceAbility::Grant(index))
        }
        ObjectAbility::Lent(..) => {
            let (card, face, i, _) = obs.lent_ability(t, slot, ability)?;
            (card, face, i)
        }
    })
}

/// An activated ability of an object's own face that is not a mana ability, as an activation
/// of it would be offered.
pub struct OwnActivated {
    /// Its index among the face's abilities, as [`Candidate::Activate`] names it.
    pub ability: u8,
    /// [`CandidateView::nth`](super::CandidateView::nth).
    pub nth: u8,
    /// The Class level the ability grants, when it is a level bar.
    pub level: Option<u8>,
    /// The keyword the chooser captions the ability with, where it has one.
    pub keyword: Option<WayKeyword>,
    /// What an activation of it is called.
    pub label: Msg,
}

/// Each activated ability of the face the object in `slot` has up that is not a mana
/// ability and works in the object's current zone, in the order the face lists them, whether
/// or not it may be activated now
/// ([CR 602.5](https://yawgatog.com/resources/magic-rules/#R6025): "A player can't begin to
/// activate an ability that's prohibited from being activated").
pub fn own_activated<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Vec<OwnActivated> {
    let Some(card) = obs.card(slot) else {
        return Vec::new();
    };
    let object = obs.object(slot);
    let zone = object.zone();
    let abilities = t.def(card).face(object.face()).abilities;
    (abilities.iter().enumerate())
        .filter(|(_, a)| a.kind() == AbilityKind::Activated && a.zones().contains(zone))
        .map(|(i, printed)| {
            let ability = u8::try_from(i).expect("a face has fewer than 256 abilities");
            let activate = Opt::Activate {
                slot,
                ability: ObjectAbility::own(ability),
            };
            OwnActivated {
                ability,
                nth: ability_order(abilities, ability).1,
                level: match printed.designation() {
                    vellum_card::Designation::LevelUp(level) => Some(level),
                    _ => None,
                },
                keyword: WayKeyword::of(printed),
                label: candidate(t, obs, activate).label,
            }
        })
        .collect()
}

/// The effective cost of activating the ability in the current position, if the viewer knows
/// the card.
fn activated_cost<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: ObjectAbility,
) -> Option<Msg> {
    let (card, face, ability) = face_ability(t, obs, slot, ability)?;
    let ability = t.def(card).face(face).ability(ability);
    let mut cost = *ability.cost();
    if costs_nothing(t, obs, slot, ability) {
        cost = vellum_card::Cost::mana(ManaCost::NONE);
    }
    cost.mana = activation_mana(t, obs, slot, ability).unwrap_or(cost.mana);
    if ability.is_cycling() {
        return Some(cycling_cost(cost));
    }
    cost = total_loyalty(t, obs, slot, cost);
    Some(cost_text(
        &cost,
        ability.exiles_permanent(),
        ability.is_crew() || ability.taps_for_keyword(),
        t.def(card).face_name(face),
    ))
}

/// Whether the player pays {0} rather than the cost of `ability` of the object in `slot`, as Forge
/// Anew says of the first equip ability of a turn.
pub(super) fn costs_nothing<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: &vellum_card::Ability,
) -> bool {
    obs.controller_or_owner(slot).is_some_and(|player| {
        vellum_engine::activation_costs_nothing(obs.shown(), t, player, slot, ability)
    })
}

pub(super) fn activation_mana<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: &vellum_card::Ability,
) -> Option<ManaCost> {
    let player = obs.controller_or_owner(slot)?;
    vellum_engine::activation_mana(obs.shown(), t, player, slot, ability).ok()
}

/// Whether activating ability `ability` of the object in `slot` is ninjutsu
/// ([`vellum_card::Ability::is_ninjutsu`]), as far as the viewer of `obs` knows the card.
pub fn activates_ninjutsu<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    face_ability(t, obs, slot, ability)
        .is_some_and(|(c, face, a)| t.def(c).face(face).ability(a).is_ninjutsu())
}

/// The label of activating ability `ability` of the object in `slot`, which is named `card`:
/// the card and the cost as Oracle text writes them, or what one of reconfigure's two abilities
/// does, since both have the same cost (`sybcO8S7x6A 15:32.83`), or ninjutsu by its keyword, as
/// Arena names it over its frame in the card's "Choose One" (`0VsYGs88NXA 27:51.75`), where the
/// frame shows its cost.
pub(super) fn activate_label<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: ObjectAbility,
    card: Arg,
) -> Msg {
    let keyword = face_ability(t, obs, slot, ability)
        .and_then(|(c, face, a)| WayKeyword::of(t.def(c).face(face).ability(a)));
    match keyword {
        Some(WayKeyword::Ninjutsu) => return Msg::prompt_candidate_ninjutsu(),
        Some(WayKeyword::Attach) => return Msg::prompt_candidate_attach(),
        Some(WayKeyword::Unattach) => return Msg::prompt_candidate_unattach(),
        _ => {}
    }
    match activated_cost(t, obs, slot, ability) {
        Some(cost) => Msg::prompt_candidate_activate_cost(card, cost),
        None => Msg::prompt_candidate_activate(card),
    }
}
