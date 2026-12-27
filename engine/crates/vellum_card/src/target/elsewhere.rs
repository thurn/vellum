//! Targets in the zones that all players share and that hold no permanent or spell: exile and the
//! ante zone.

use super::{TargetKind, TargetSpec};
use crate::filter::Filter;

impl TargetSpec {
    /// "Target exiled card [that passes `filter`]", whoever owns it.
    pub const fn exiled_card(filter: Filter) -> TargetSpec {
        TargetSpec::one(TargetKind::ExiledCard, filter)
    }

    /// "Target [permanent] or suspended card": what `filter` accepts of the permanents and of the
    /// cards in exile, such as [`Filter::PERMANENT_OR_SUSPENDED`].
    pub const fn permanent_or_exiled(filter: Filter) -> TargetSpec {
        TargetSpec::one(TargetKind::PermanentOrExiledCard, filter)
    }

    /// "Target [card that passes `filter`] exiled with this", linked to it by the ability that
    /// exiled it ([`crate::effect::Objects::ExiledWithThis`]).
    pub const fn exiled_with_this(filter: Filter) -> TargetSpec {
        TargetSpec {
            with_this: true,
            ..TargetSpec::exiled_card(filter)
        }
    }

    /// "Target card in the ante" that passes `filter`, whoever owns it ([CR 400.1]): "The
    /// battlefield, stack, exile, ante, and command zones are shared by all players."
    ///
    /// [CR 400.1]: https://yawgatog.com/resources/magic-rules/#R4001
    pub const fn ante_card(filter: Filter) -> TargetSpec {
        TargetSpec::one(TargetKind::AnteCard, filter)
    }
}
