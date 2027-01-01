//! The party beside a card that counts one: how many creatures it has, and which creature types
//! would add to it. MTG Arena shows the number on the card on the battlefield, on the stack and
//! in the hand, and the types when the card is inspected (`5kkWu5BExSs` 23:41.0, 24:10.5).
//!
//! See [CR 700.8](https://yawgatog.com/resources/magic-rules/#R7008), which
//! `vellum_kernel::query::party` implements.

use vellum_engine::card::{Ability, Amount, Node, Players, Subtype};
use vellum_engine::table::Capability;
use vellum_engine::{GameTable, Layout, Observation, Seat, Zone};
use vellum_protocol::protocol::PartyView;

/// Whether `ability` counts its controller's party.
fn counts(ability: &Ability) -> bool {
    let mut found = false;
    ability.walk(&mut |node| {
        found |= matches!(node, Node::Amount(Amount::Party(Players::You)));
    });
    found
}

/// The party of the card in `slot` ([`super::ObjectRecord::party`]). The creatures on the
/// battlefield are public, so every player who knows the card sees its count. A permanent's
/// abilities are read as they are now, so a copy counts and one that lost them does not. A game
/// without a card that counts a party pays one capability test.
pub(super) fn of<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
) -> Option<PartyView> {
    if !t.can(Capability::CountsParty) {
        return None;
    }
    let object = obs.object(slot);
    if object.face().is_face_down() {
        return None;
    }
    let state = obs.shown();
    let (player, counted) = match object.zone() {
        Zone::Battlefield if object.on_battlefield() => (
            obs.controller(slot),
            state.abilities(t, slot).any(|(_, ability)| counts(ability)),
        ),
        zone @ (Zone::Hand | Zone::Stack) if obs.knows(slot) => (
            if zone == Zone::Hand {
                object.owner()?
            } else {
                obs.controller(slot)
            },
            state.copiable(slot).face(t).abilities.iter().any(counts),
        ),
        _ => return None,
    };
    if !counted {
        return None;
    }
    let size = state.party_size(t, player);
    let openings = state.party_openings(t, player, size);
    Some(PartyView {
        size,
        openings: openings.map(Subtype::name).map(str::to_owned).collect(),
    })
}

/// The size of the party of `controller`, for the card of `ability` on the stack.
pub(super) fn of_ability<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    controller: Seat,
    ability: &Ability,
) -> Option<u8> {
    (t.can(Capability::CountsParty) && counts(ability))
        .then(|| obs.shown().party_size(t, controller))
}
