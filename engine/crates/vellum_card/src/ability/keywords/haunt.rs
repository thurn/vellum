//! Haunt ([CR 702.55a]): "Haunt is a triggered ability. “Haunt” on a permanent means “When this
//! permanent is put into a graveyard from the battlefield, exile it haunting target creature.”
//! “Haunt” on an instant or sorcery spell means “When this spell is put into a graveyard during
//! its resolution, exile it haunting target creature.”"
//!
//! [CR 702.55a]: https://yawgatog.com/resources/magic-rules/#R70255a

use crate::effect::{Effect, KeywordEffect};
use crate::ids::{Zone, ZoneSet};
use crate::target::TargetSpec;
use crate::trigger::{Subject, Trigger, TriggerEvent};
use crate::{Ability, Behavior};

/// "When this dies" for a permanent's haunt ability, distinct by address so [`Ability::is_haunt`]
/// recognizes it.
static HAUNT_DIES: Trigger = Trigger::DIES;

/// "When this spell is put into a graveyard during its resolution" for an instant or sorcery's
/// haunt ability.
static HAUNT_SPELL: Trigger = Trigger::of(TriggerEvent::PutIntoGraveyardByResolving, Subject::This);

/// Haunt's target: "target creature".
static HAUNT_TARGET: TargetSpec = TargetSpec::creature();

/// Haunt's effect: "exile this card haunting target creature".
static HAUNT_EFFECT: Effect = Effect::Keyword(&KeywordEffect::Haunt);

impl Ability {
    /// "Haunt" of a permanent ([CR 702.55a]): "When this permanent is put into a graveyard from
    /// the battlefield, exile it haunting target creature." Works on the battlefield.
    ///
    /// [CR 702.55a]: https://yawgatog.com/resources/magic-rules/#R70255a
    pub const fn haunt() -> Ability {
        Ability::triggered(&HAUNT_DIES)
            .target(&HAUNT_TARGET)
            .effect(&HAUNT_EFFECT)
    }

    /// "Haunt" of an instant or sorcery spell ([CR 702.55a]): "When this spell is put into a
    /// graveyard during its resolution, exile it haunting target creature." Works in the
    /// graveyard.
    ///
    /// [CR 702.55a]: https://yawgatog.com/resources/magic-rules/#R70255a
    pub const fn haunt_spell() -> Ability {
        Ability::triggered(&HAUNT_SPELL)
            .in_zones(ZoneSet::of(Zone::Graveyard))
            .target(&HAUNT_TARGET)
            .effect(&HAUNT_EFFECT)
    }

    /// Whether this ability is a permanent's haunt ability ([`Ability::haunt`]).
    pub fn is_haunt_permanent(&self) -> bool {
        matches!(self.trigger(), Some(t) if std::ptr::eq(t, &raw const HAUNT_DIES))
            && matches!(self.body(), Behavior::Data(e) if std::ptr::eq(e, &raw const HAUNT_EFFECT))
    }

    /// Whether this ability is an instant or sorcery spell's haunt ability
    /// ([`Ability::haunt_spell`]).
    pub fn is_haunt_spell(&self) -> bool {
        matches!(self.trigger(), Some(t) if std::ptr::eq(t, &raw const HAUNT_SPELL))
            && matches!(self.body(), Behavior::Data(e) if std::ptr::eq(e, &raw const HAUNT_EFFECT))
    }

    /// Whether this ability is either haunt ability ([`Ability::haunt`] or
    /// [`Ability::haunt_spell`]).
    pub fn is_haunt(&self) -> bool {
        self.is_haunt_permanent() || self.is_haunt_spell()
    }
}
