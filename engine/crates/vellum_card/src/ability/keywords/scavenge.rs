//! Scavenge, an activated ability of a creature card in a graveyard that turns its power into
//! +1/+1 counters ([CR 702.97a]).
//!
//! [CR 702.97a]: https://yawgatog.com/resources/magic-rules/#R70297a

use crate::counter::CounterKind;
use crate::effect::{Amount, Effect, Objects};
use crate::ids::{Zone, ZoneSet};
use crate::index::SpecIx;
use crate::target::TargetSpec;
use crate::{Ability, Behavior};

/// "Put a number of +1/+1 counters equal to this card's power on target creature." The cost has
/// exiled the card by the time this resolves, so its power is read where it lies.
static SCAVENGE_PUTS: Effect = Effect::AddCounters {
    objects: Objects::Target(SpecIx::new(0)),
    kind: CounterKind::PlusOne,
    count: Amount::Power(Objects::ThisIn(Zone::Exile)),
};

static CREATURE: TargetSpec = TargetSpec::creature();

impl Ability {
    /// Scavenge [cost] ([CR 702.97a]): "“Scavenge [cost]” means “[Cost], Exile this card from
    /// your graveyard: Put a number of +1/+1 counters equal to the power of the card you
    /// exiled on target creature. Activate only as a sorcery.”" Bannerhide Krushok.
    ///
    /// [CR 702.97a]: https://yawgatog.com/resources/magic-rules/#R70297a
    pub const fn scavenge(mana: crate::ManaCost) -> Ability {
        Ability::activated(crate::Cost::of(mana, &[crate::CostPart::EXILE]))
            .in_zones(ZoneSet::GRAVEYARD)
            .as_a_sorcery()
            .target(&CREATURE)
            .effect(&SCAVENGE_PUTS)
    }

    /// Whether this is a scavenge ability ([`Ability::scavenge`]).
    pub fn is_scavenge(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const SCAVENGE_PUTS))
    }
}
