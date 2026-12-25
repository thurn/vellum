//! An opening for "whenever you cast [a spell], [do something to] another target [permanent]".
//!
//! The ordinary boards give player 0 no permanent but lands and the source, which is not
//! "another". The trigger is then removed for having no target (see CR 603.3d), so nothing its
//! effect says could be told from a neighbour. Guru Pathik puts a counter on "another target
//! creature you control".

use vellum_card::{Ability, CardDef, Subject, TargetKind, TriggerEvent, Zone};
use vellum_scenario::{P0, P1};

use super::apart::{IN_PLAY, bare};
use super::sequences::{add_mana_lands, find_safe_permanent};
use crate::CARDS;
use crate::derive::play::Stimulus;
use crate::derive::recipe::{Opening, cast_partner, matches, players};

/// Cast a spell the trigger `ability` waits for while a permanent other than the source can be
/// its target.
pub(super) fn opening(def: &'static CardDef, ability: &Ability) -> Option<Opening> {
    let trigger = ability.trigger().filter(|t| !t.delayed)?;
    let (TriggerEvent::Casts, Subject::A(filter)) = (trigger.event, trigger.subject) else {
        return None;
    };
    if !players(trigger.whose).contains(&P0) {
        return None;
    }
    let target = (ability.targets().iter())
        .find(|target| target.other && target.kind == TargetKind::Permanent)?;
    let (seat, other) = [P0, P1].into_iter().find_map(|seat| {
        let fits = |card: &CardDef| matches(target.filter, card, seat, Zone::Battlefield);
        find_safe_permanent(def, fits).map(|card| (seat, card))
    })?;
    let spell = cast_partner(def, P0, filter, Zone::Stack)?;
    let mut opening = bare(def, IN_PLAY, "cast a matching spell beside another target");
    opening.permanent(seat, other);
    opening.admit(def, other);
    add_mana_lands(&mut opening, P0, CARDS.get(spell)?.front().cost);
    opening.cast(def, P0, spell);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}
