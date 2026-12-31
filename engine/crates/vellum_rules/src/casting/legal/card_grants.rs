//! Activating the abilities that effects give cards in a graveyard, a hand or exile, as "Target creature card in
//! your graveyard gains embalm until end of turn" and "Each artifact card in your graveyard has
//! unearth {1}{B}{R}." do of the first, and "Each creature card in your hand has ninjutsu
//! {2}{U}{B}." of the second. "That nonland card gains "Exile a card from your hand: ..."" does of a
//! card that the same effect exiled.
//!
//! Implements: none. Lists what `State::card_grants` finds on cards as activation options.

use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, ObjectAbility};
use crate::decision::{OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;

use super::Situation;
use super::activation::{activation_failure, has_no_effect, prohibited};

/// Appends the abilities that effects gave the cards in the player's graveyard, hand and exile and that
/// they can activate now. Two effects that give one card the same ability give it two instances, and
/// activating either does the same thing (see [CR 113.2c]), so the first alone is offered. With
/// `special`, only special actions are, as while a spell with split second is on the stack.
///
/// [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
#[cold]
#[inline(never)]
pub(super) fn options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    (prunes, special): (bool, bool),
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let given = s.cards_given_abilities(t, zones(s, now.player));
    for slot in s.unstacked(collapse(s, given)).sorted(|slot| slot) {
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
            if (!special || a.is_special_action())
                && !banned(s, t, now.player, slot, a)
                && activation_failure::<L, TARGETS, true>(s, t, now, slot, ability, a).is_none()
                && !(prunes && has_no_effect(s, t, slot, ability, a))
            {
                out.push(Opt::Activate { slot, ability })?;
            }
        }
    }
    Ok(())
}

/// Whether a ban on activating the abilities of some sources stops `player` from activating `a`,
/// an ability an effect gave the card in `slot` (see [CR 602.5]): "A player can't begin to activate
/// an ability that's prohibited from being activated." A special action is no activated ability.
///
/// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
fn banned<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
) -> bool {
    !a.is_special_action() && prohibited(s, t, player, slot)
}

/// The cards that `player` owns in the zones where effects give cards abilities.
fn zones<L: Layout>(s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
    s.zone(ZoneKey::Of(player, Zone::Graveyard))
        | s.zone(ZoneKey::Of(player, Zone::Hand))
        | s.zone(ZoneKey::Of(player, Zone::Exile))
}

/// Whether `now`'s player can activate an ability that effects give the card in `slot`, one in
/// their graveyard, hand or exile ([`options`]).
#[cold]
#[inline(never)]
pub(super) fn activates<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
) -> bool {
    zones(s, now.player).contains(slot)
        && (0u8..).zip(s.card_grants(t, slot)).any(|(k, grant)| {
            let a = grant.ability(t);
            let ability = ObjectAbility::CardGrant(k);
            a.kind() == AbilityKind::Activated
                && !banned(s, t, now.player, slot, a)
                && activation_failure::<L, TARGETS, true>(s, t, now, slot, ability, a).is_none()
        })
}
