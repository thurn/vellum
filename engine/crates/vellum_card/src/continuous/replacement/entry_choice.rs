//! What a permanent does, once for each object it chooses, as it enters
//! ([`super::Rewrite::ForEach`]): devour's sacrifice and amplify's reveal, and the
//! constructors of the replacements that choose as their permanent enters.

use super::{Replacement, Rewrite};
use crate::characteristics::Keywords;
use crate::counter::CounterKind;
use crate::filter::Filter;

/// The action a [`super::Rewrite::ForEach`] replacement has its controller take with each
/// object chosen as the permanent enters, before it enters (see CR 614.12a). The permanent
/// enters with `per` +1/+1 counters for each object chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntryAction {
    /// Sacrifice each chosen permanent, among the other permanents its controller controls:
    /// devour ([CR 702.82a]): "“Devour N” means “As this object enters, you may sacrifice any
    /// number of creatures. This permanent enters with N +1/+1 counters on it for each
    /// creature sacrificed this way.”" Devour [quality] sacrifices the permanents its filter
    /// accepts instead ([CR 702.82c]), and the number sacrificed is what the permanent
    /// "devoured" ([CR 702.82b], [`crate::Amount::Devoured`]). Mycoloth and Thromok the
    /// Insatiable have devour, Caprichrome has devour artifact and Feasting Hobbit has devour
    /// Food.
    ///
    /// [CR 702.82a]: https://yawgatog.com/resources/magic-rules/#R70282a
    /// [CR 702.82b]: https://yawgatog.com/resources/magic-rules/#R70282b
    /// [CR 702.82c]: https://yawgatog.com/resources/magic-rules/#R70282c
    Sacrifice,
    /// Reveal each chosen card from its controller's hand: amplify ([CR 702.38a]): "“Amplify
    /// N” means “As this object enters, reveal any number of cards from your hand that share a
    /// creature type with it. This permanent enters with N +1/+1 counters on it for each card
    /// revealed this way. You can't reveal this card or any other cards that are entering the
    /// battlefield at the same time as this card.”" Aven Warhawk, Kilnmouth Dragon and Canopy
    /// Crawler have amplify.
    ///
    /// [CR 702.38a]: https://yawgatog.com/resources/magic-rules/#R70238a
    RevealFromHand,
}

impl Replacement {
    /// Devour N [quality] ([`EntryAction::Sacrifice`]): "As this enters, you may sacrifice any
    /// number of [permanents `filter` accepts]. It enters with N +1/+1 counters on it for each
    /// one sacrificed this way." A card with devour [quality] keeps it in a static and hands it
    /// to [`crate::Ability::devour_filtered`]; plain devour is [`crate::Ability::devour`].
    pub const fn devour(per: u8, filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::Sacrifice,
            per,
            filter,
        })
    }

    /// Amplify N ([`EntryAction::RevealFromHand`]): "As this enters, reveal any number of cards
    /// from your hand that share a creature type with it. It enters with N +1/+1 counters on
    /// it for each card revealed this way."
    pub const fn amplify(per: u8) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::RevealFromHand,
            per,
            filter: &Filter::SharesCreatureTypeWithThis,
        })
    }

    /// Tribute N ([CR 702.104a]): "“Tribute N” means “As this creature enters, choose an
    /// opponent. That player may put an additional N +1/+1 counters on it as it enters.”"
    /// Whether it was paid is [`crate::Condition::TributeNotPaid`] ([CR 702.104b]). Thunder
    /// Brute, Nessian Demolok and Oracle of Bones have it.
    ///
    /// [CR 702.104a]: https://yawgatog.com/resources/magic-rules/#R702104a
    /// [CR 702.104b]: https://yawgatog.com/resources/magic-rules/#R702104b
    pub const fn tribute(n: u8) -> Replacement {
        Replacement::this_enters(Rewrite::Tribute(n))
    }

    /// Riot ([`Rewrite::MayAddCounter`]): "You may have this permanent enter with an
    /// additional +1/+1 counter on it. If you don't, it gains haste."
    pub const fn riot() -> Replacement {
        Replacement::this_enters(Rewrite::MayAddCounter {
            kind: CounterKind::PlusOne,
            otherwise: Keywords::HASTE,
        })
    }

    /// Unleash's first ability ([`Rewrite::MayAddCounter`]): "You may have this permanent
    /// enter with an additional +1/+1 counter on it."
    pub const fn unleash() -> Replacement {
        Replacement::this_enters(Rewrite::MayAddCounter {
            kind: CounterKind::PlusOne,
            otherwise: Keywords::NONE,
        })
    }
}
