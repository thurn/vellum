//! A rule change that gives permanent spells evoke ([`Governed::GrantEvoke`]): its cost, its zone
//! and the triggered ability its face lists for the permanents those spells become.

use super::{Checked, Malformed};
use crate::ability::Ability;
use crate::continuous::{Governed, When};
use crate::definition::Face;
use crate::effect::Players;
use crate::ids::Zone;

/// Whether one of `abilities` is [`Ability::evoke`].
const fn lists_evoke(abilities: &[Ability]) -> bool {
    let mut i = 0;
    while i < abilities.len() {
        if abilities[i].is_evoke() {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether a rule change of `face` gives spells evoke.
pub(super) const fn gives(face: &Face) -> bool {
    let mut i = 0;
    while i < face.abilities.len() {
        if let Some(rule) = face.abilities[i].rule()
            && matches!(rule.what, Governed::GrantEvoke { .. })
        {
            return true;
        }
        i += 1;
    }
    false
}

/// Each such rule change of `face` is for "you", from a zone where cards are offered for a cost of
/// their own, with a cost that has no {X}, and `face` grants [`Ability::evoke`]
/// ([`Malformed::GivenEvoke`]).
pub(super) const fn face(face: &Face) -> Checked {
    let mut i = 0;
    while i < face.abilities.len() {
        if let Some(rule) = face.abilities[i].rule()
            && let Governed::GrantEvoke { from, cost, .. } = rule.what
            && !(matches!(rule.when, When::AsUsual)
                && matches!(rule.players, Players::You)
                && matches!(from, Zone::Hand | Zone::Library | Zone::Exile)
                && cost.x == 0
                && lists_evoke(face.grants))
        {
            return Err(Malformed::GivenEvoke);
        }
        i += 1;
    }
    Ok(())
}
