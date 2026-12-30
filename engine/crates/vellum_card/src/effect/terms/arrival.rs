//! How a permanent arrives on the battlefield.

use super::{Attacking, Defenders};
use crate::CounterKind;
use crate::effect::{Amount, Players};

/// How a permanent arrives on the battlefield: a created token
/// ([`crate::Effect::CreateTokens`], [`crate::Effect::CreateCopies`]) or one put there
/// ([`PutOnto::arrival`](crate::PutOnto::arrival)). A token's creator is its owner and controls it
/// ([CR 111.2](https://yawgatog.com/resources/magic-rules/#R1112)): "The player who creates a
/// token is its owner. The token enters the battlefield under that player's control." Generous
/// Plunderer's opponent's tapped Treasure, Hero of Bladehold's tapped and attacking Soldiers
/// and Flamerush Rider's tapped and attacking copy arrive this way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Arrival {
    /// "Tapped": it enters tapped, so it never becomes tapped (see CR 603.2e).
    pub tapped: bool,
    /// "And attacking": what it attacks as it enters (see CR 508.4), or `None` for not in
    /// combat.
    pub attacking: Option<Attacking>,
    /// "With [n] [kind] counters on it": counters it is given as it enters (see CR 122.6), as
    /// [`PutOnto::counters`](crate::PutOnto::counters) says.
    pub counters: &'static [(CounterKind, Amount)],
    /// "Attached to that creature": the permanent a token copy of an Aura or Equipment enters
    /// attached to ([`crate::Effect::CreateCopies`]). Where it names several, one copy is created
    /// for each, all in one event: "for each other attacking creature you control, create a token
    /// that's a copy of that Aura attached to that creature" (Three Dog, Galaxy News DJ). An Aura that can't enchant it isn't
    /// created ([CR 303.4i]): "If the Aura is a token, it isn't created." An Equipment that can't
    /// equip it enters unattached, as any other permanent does ([CR 301.5e]): "If an effect
    /// attempts to put an Equipment ... onto the battlefield attached to either an object it can't
    /// legally equip or an object that is undefined, the Equipment enters the battlefield
    /// unattached." Arna Kennerüd, Skycaptain.
    ///
    /// [CR 303.4i]: https://yawgatog.com/resources/magic-rules/#R3034i
    /// [CR 301.5e]: https://yawgatog.com/resources/magic-rules/#R3015e
    pub attached_to: Option<&'static crate::effect::Objects>,
}

impl Arrival {
    /// Untapped, not attacking, with no counters and attached to nothing.
    pub const NONE: Arrival = Arrival {
        tapped: false,
        attacking: None,
        counters: &[],
        attached_to: None,
    };
    /// "Tapped": Magda, the Hoardmaster's Treasure and Baloth Prime's Beast.
    pub const TAPPED: Arrival = Arrival {
        tapped: true,
        ..Arrival::NONE
    };

    /// Hero of Bladehold's Soldiers enter "tapped and attacking" and can attack a player,
    /// planeswalker or battle (see CR 508.4). Adeline, Resplendent Cathar's Human attacks
    /// "that player or a planeswalker they control". See [`Defenders::of`].
    pub const fn attacking(players: Players) -> Arrival {
        Arrival {
            tapped: true,
            attacking: Some(Attacking::Players(Defenders::of(players))),
            ..Arrival::NONE
        }
    }

    /// A token that is "tapped and attacking that opponent", and no planeswalker of theirs
    /// ([`Attacking::ThatPlayer`]).
    pub const fn attacking_that_player() -> Arrival {
        Arrival {
            tapped: true,
            attacking: Some(Attacking::ThatPlayer),
            ..Arrival::NONE
        }
    }

    /// "Attached to [the permanent `host` names]" ([`Arrival::attached_to`]).
    pub const fn attached_to(host: &'static crate::effect::Objects) -> Arrival {
        Arrival {
            attached_to: Some(host),
            ..Arrival::NONE
        }
    }

    /// Whether one copy is created for each of a group of permanents, attached to it, so that none
    /// is created for an empty group: "for each other attacking creature you control, create a
    /// token that's a copy of that Aura attached to that creature".
    pub const fn one_for_each_host(&self) -> bool {
        matches!(
            self.attached_to,
            Some(
                crate::effect::Objects::All { .. }
                    | crate::effect::Objects::Other(crate::effect::Objects::All { .. })
            )
        )
    }

    /// Whether it arrives as a permanent does by default: untapped, not attacking, with no
    /// counters and attached to nothing.
    pub const fn is_none(&self) -> bool {
        !self.tapped
            && self.attacking.is_none()
            && self.counters.is_empty()
            && self.attached_to.is_none()
    }
}
