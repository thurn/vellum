//! Activating the abilities that effects give cards in a graveyard, as "Target creature card in
//! your graveyard gains embalm until end of turn" and "Each artifact card in your graveyard has
//! unearth {1}{B}{R}." do.
//!
//! Implements: none. Lists what `State::card_grants` finds on cards as activation options.

use crate::card::{AbilityKind, ObjectAbility};
use crate::decision::{OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;

use super::Situation;
use super::activation::{activation_failure, has_no_effect};

/// Appends the abilities that effects gave the cards in the player's graveyard and that they can
/// activate now. Two effects that give one card the same ability give it two instances, and
/// activating either does the same thing (see [CR 113.2c]), so the first alone is offered.
///
/// [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
#[cold]
#[inline(never)]
pub(super) fn options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    prunes: bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let given = s.cards_given_abilities(t, s.zone(ZoneKey::Of(now.player, Zone::Graveyard)));
    for slot in collapse(s, given).sorted(|slot| slot) {
        for k in 0u8.. {
            let Some(grant) = s.card_grant(t, slot, k) else {
                break;
            };
            if (0..k).any(|earlier| s.card_grant(t, slot, earlier) == Some(grant)) {
                continue;
            }
            let Some(a) = Some(grant.ability(t)).filter(|a| a.kind() == AbilityKind::Activated)
            else {
                continue;
            };
            let ability = ObjectAbility::CardGrant(k);
            if activation_failure::<L, TARGETS, true>(s, t, now, slot, ability, a).is_none()
                && !(prunes && has_no_effect(s, t, slot, ability, a))
            {
                out.push(Opt::Activate { slot, ability })?;
            }
        }
    }
    Ok(())
}

/// Whether `now`'s player can activate an ability that effects give the card in `slot`, one in
/// their graveyard ([`options`]).
#[cold]
#[inline(never)]
pub(super) fn activates<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
) -> bool {
    s.zone(ZoneKey::Of(now.player, Zone::Graveyard))
        .contains(slot)
        && (0u8..).zip(s.card_grants(t, slot)).any(|(k, grant)| {
            let a = grant.ability(t);
            let ability = ObjectAbility::CardGrant(k);
            a.kind() == AbilityKind::Activated
                && activation_failure::<L, TARGETS, true>(s, t, now, slot, ability, a).is_none()
        })
}
