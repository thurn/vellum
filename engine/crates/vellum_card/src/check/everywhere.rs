//! What the check admits of a continuous effect on objects in every zone
//! ([`crate::Objects::Everywhere`]): the changes it may make and the condition it may have.

use super::Scope;
use crate::characteristics::Keywords;
use crate::continuous::{LayerSpec, Modification};
use crate::effect::{Condition, Players, TurnPoint};
use crate::filter::Filter;
use crate::ids::Zone;

/// The keywords the rules read from continuous effects that reach other zones (`State::elsewhere`):
/// lifelink and deathtouch on spells, and flash on cards cast from outside the battlefield.
const ELSEWHERE_KEYWORDS: Keywords = Keywords::LIFELINK
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::FLASH);

/// Whether every one of `modifications` changes card types, supertypes, subtypes or colors, grants
/// keywords the rules read off the battlefield, grants escape, retrace, dredge, mayhem or flashback to cards in a graveyard, miracle to cards in a hand, or an
/// activated ability to cards in either, or a cast trigger to spells: the changes an effect on objects in every zone may make ([`Malformed::Everywhere`]).
const fn reaches_every_zone(modifications: &[Modification]) -> bool {
    let mut i = 0;
    while i < modifications.len() {
        let ok = matches!(
            modifications[i],
            Modification::AddTypes(_)
                | Modification::AddSupertypes(_)
                | Modification::RemoveSubtype(_)
                | Modification::RemoveTypes(_)
                | Modification::SetTypes(_)
                | Modification::AddSubtypeWord(_)
                | Modification::SetSubtypeWord(_)
                | Modification::SetColorWords(_)
                | Modification::AddColorWords(_)
                | Modification::Chosen {
                    kind: crate::ChosenKind::Color | crate::ChosenKind::CreatureType,
                    ..
                }
                | Modification::Chosen {
                    kind: crate::ChosenKind::BasicLandType,
                    set: false,
                }
                | Modification::GrantEscape
                | Modification::GrantRetrace
                | Modification::GrantJumpStart
                | Modification::GrantBeamMeUp { .. }
                | Modification::GrantMiracle(_)
                | Modification::GrantMiracleReduced(_)
                | Modification::GrantDredge(_)
                | Modification::GrantMayhem
                | Modification::GrantFlashback { .. }
                | Modification::GrantToCards(_)
                | Modification::GrantEncoreForManaValue
                | Modification::AddEveryCreatureType
                | Modification::AddEveryNonbasicLandType
                | Modification::CopyCreatureTypesFrom(_)
                | Modification::StickerAbilities(_)
                | Modification::GrantOthers
                | Modification::LoseAllAbilities
                | Modification::ModifyPt(_, _)
        ) || matches!(
            modifications[i],
            Modification::AddKeywords(keys) if (keys.0 & !ELSEWHERE_KEYWORDS.0) == 0
        );
        if !ok {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether every one of `modifications` grants a way to cast a card from a graveyard: escape,
/// retrace, mayhem or flashback, or an ability to activate there or in a hand. The rules read these of the card
/// as it could be cast or activated, so a condition on them is read then too.
const fn grants_graveyard_casts(modifications: &[Modification]) -> bool {
    let mut i = 0;
    while i < modifications.len() {
        if !matches!(
            modifications[i],
            Modification::GrantEscape
                | Modification::GrantRetrace
                | Modification::GrantJumpStart
                | Modification::GrantBeamMeUp { .. }
                | Modification::GrantMayhem
                | Modification::GrantFlashback { .. }
                | Modification::GrantToCards(_)
                | Modification::GrantEncoreForManaValue
        ) {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether `condition` asks only whose turn it is, of the source's controller or of their
/// opponents, as Six's "During your turn" does, or which phase of that turn, as "During your main
/// phase" does: the condition an effect on objects in every zone may have, read as a card is cast.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other condition is refused"
)]
const fn asks_turn(condition: &Condition) -> bool {
    match condition {
        Condition::TurnOf(Players::You | Players::EachOpponent)
        | Condition::During {
            turn: Some(Players::You | Players::EachOpponent),
            point: TurnPoint::Phase(_),
        } => true,
        Condition::Not(inner) => asks_turn(inner),
        _ => false,
    }
}

/// Whether the check admits `layer`, an effect on objects in every zone: its changes are ones
/// such an effect may make, and its condition, if any, asks only whose turn or phase it is of an effect
/// that grants a way to cast from a graveyard or an ability to activate there. Ability removal
/// on objects in every zone is admitted only when filtered to graveyards (see CR 613.1f).
pub(super) const fn admits_everywhere(layer: &LayerSpec) -> bool {
    reaches_every_zone(layer.modifications)
        && (!removes_abilities(layer.modifications)
            || matches!(layer.affected, crate::Objects::Everywhere(filter) if in_graveyard(&filter)))
        && match &layer.condition {
            None => true,
            Some(condition) => grants_graveyard_casts(layer.modifications) && asks_turn(condition),
        }
}

/// Whether any of `modifications` removes abilities.
const fn removes_abilities(modifications: &[Modification]) -> bool {
    let mut i = 0;
    while i < modifications.len() {
        if matches!(modifications[i], Modification::LoseAllAbilities) {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether `filter` is, or is a list that has, [`Filter::InZone`] of a graveyard.
const fn in_graveyard(filter: &Filter) -> bool {
    if let Filter::All(all) = filter {
        let mut i = 0;
        while i < all.len() {
            if in_graveyard(&all[i]) {
                return true;
            }
            i += 1;
        }
        return false;
    }
    matches!(filter, Filter::InZone(Zone::Graveyard))
}

impl Scope<'_> {
    /// Whether `filter`, of what `layer` affects, asks for the stack if `layer` gives a triggered
    /// ability that works there: given to cards anywhere else, the ability would do nothing.
    pub(super) const fn gives_spells_where_they_are(
        self,
        layer: &LayerSpec,
        filter: &Filter,
    ) -> bool {
        let mut i = 0;
        while i < layer.modifications.len() {
            if let Modification::GrantToCards(grant) = &layer.modifications[i]
                && self.given_to_spells(*grant)
                && !on_the_stack(filter)
            {
                return false;
            }
            i += 1;
        }
        true
    }
}

/// Whether `filter` is, or is a list that has, [`Filter::InZone`] of the stack.
const fn on_the_stack(filter: &Filter) -> bool {
    if let Filter::All(all) = filter {
        let mut i = 0;
        while i < all.len() {
            if on_the_stack(&all[i]) {
                return true;
            }
            i += 1;
        }
        return false;
    }
    matches!(filter, Filter::InZone(Zone::Stack))
}
