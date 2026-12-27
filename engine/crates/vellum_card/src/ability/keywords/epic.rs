//! Epic ([CR 702.50a]): a spell that copies itself at each of its controller's upkeeps for the
//! rest of the game, in which that player can't cast spells.
//!
//! [CR 702.50a]: https://yawgatog.com/resources/magic-rules/#R70250a

use crate::continuous::{Duration, Governed, RuleChange, When};
use crate::effect::{Amount, Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::TurnStep;
use crate::trigger::Trigger;
use crate::{Ability, Behavior};

/// Epic's first spell ability ([CR 702.50a]): "For the rest of the game, you can’t cast spells".
///
/// [CR 702.50a]: https://yawgatog.com/resources/magic-rules/#R70250a
pub static EPIC_LOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};

/// When epic's delayed ability triggers: "at the beginning of each of your upkeeps for the rest
/// of the game".
static EPIC_TRIGGER: Trigger =
    Trigger::step(TurnStep::Upkeep, Players::You).until(Duration::Indefinite);

/// What epic's delayed ability does: "copy this spell except for its epic ability. If the spell
/// has any targets, you may choose new targets for the copy." The rules leave the epic ability
/// out of what they keep of the spell for the copies.
static EPIC_COPY: Effect = Effect::CopySpell {
    spells: Objects::This,
    count: Amount::Fixed(1),
    except: None,
    new_targets: true,
    controller: Players::You,
};

impl Ability {
    /// Epic ([CR 702.50a]): "Epic represents two spell abilities, one of which creates a delayed
    /// triggered ability. “Epic” means “For the rest of the game, you can’t cast spells,” and “At
    /// the beginning of each of your upkeeps for the rest of the game, copy this spell except for
    /// its epic ability. If the spell has any targets, you may choose new targets for the
    /// copy.”"
    ///
    /// The ability is the delayed triggered ability. As a spell whose face has one finishes
    /// following its instructions, the rules start [`EPIC_LOCK`] and create the ability, which
    /// triggers at every such upkeep. The card lists it after its spell ability. Endless Swarm and
    /// Neverending Torment have it.
    ///
    /// [CR 702.50a]: https://yawgatog.com/resources/magic-rules/#R70250a
    pub const fn epic() -> Ability {
        Ability::triggered(&EPIC_TRIGGER)
            .on_the_stack()
            .effect(&EPIC_COPY)
    }

    /// Whether this is epic's delayed ability ([`Ability::epic`]): no other ability copies its
    /// own spell again and again for the rest of the game.
    pub const fn is_epic(&self) -> bool {
        matches!(
            self.trigger(),
            Some(Trigger {
                until: Some(Duration::Indefinite),
                ..
            })
        ) && matches!(
            self.body(),
            Behavior::Data(Effect::CopySpell {
                spells: Objects::This,
                ..
            })
        )
    }
}
