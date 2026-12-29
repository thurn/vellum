//! Paradigm ([CR 702.192a]): a spell that exiles itself on resolution and, if it is the first
//! spell with that name its controller has resolved this game, installs a recurring delayed
//! triggered ability offering a free copy from exile at each of their first main phases.
//!
//! [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a

use crate::continuous::Duration;
use crate::effect::build::may_cast_copy_free;
use crate::effect::{Effect, Objects, Players};
use crate::ids::TurnStep;
use crate::trigger::{Trigger, TriggerEvent};
use crate::{Ability, Behavior};

/// When paradigm's delayed ability triggers: "at the beginning of each of your first main phases"
/// for the rest of the game (see [CR 702.192a]).
///
/// [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a
static PARADIGM_TRIGGER: Trigger =
    Trigger::step(TurnStep::PrecombatMain, Players::You).until(Duration::Indefinite);

/// What paradigm's delayed ability does: "you may cast a copy of it from exile without paying its
/// mana cost" (see [CR 702.192a]). The rules create a fresh copy in exile from the copiable
/// characteristics captured when the spell first resolved and offer it via `Purpose::CastOffer`.
///
/// [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a
static PARADIGM_CAST: Effect = may_cast_copy_free(Players::You, Objects::Carried);

impl Ability {
    /// Paradigm ([CR 702.192a]): exile this spell and offer a free copy on each of your first main
    /// phases if this is your first resolution of that name.
    ///
    /// The ability is the recurring delayed triggered ability installed on the first resolution of
    /// that name by its controller. As a spell whose face has one finishes its instructions, the
    /// rules run [`crate::KeywordEffect::Paradigm`], which exiles the spell and, if it was the
    /// controller's first resolution of that name, installs this delayed ability. Decorum
    /// Dissertation has it.
    ///
    /// [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a
    pub const fn paradigm() -> Ability {
        Ability::triggered(&PARADIGM_TRIGGER)
            .on_the_stack()
            .effect(&PARADIGM_CAST)
    }

    /// Whether this is paradigm's delayed ability ([`Ability::paradigm`]).
    pub const fn is_paradigm(&self) -> bool {
        matches!(
            self.trigger(),
            Some(Trigger {
                event: TriggerEvent::Step(TurnStep::PrecombatMain),
                until: Some(Duration::Indefinite),
                ..
            })
        ) && matches!(
            self.body(),
            Behavior::Data(Effect::MayCast {
                player: Players::You,
                card: Objects::Carried,
                copy: true,
                any_number: false,
                ..
            })
        )
    }
}
