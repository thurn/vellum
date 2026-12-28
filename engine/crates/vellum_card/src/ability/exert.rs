//! Exert as a creature attacks, an optional cost to attack.

use super::{Ability, AbilityKind, Limit, OfKind};
use crate::AbilityIx;
use crate::ids::ZoneSet;

impl Ability {
    /// "You may exert this creature as it attacks. When you do, [linked ability]."
    /// ([CR 701.43d]): "'You may exert [this creature] as it attacks' is an optional cost to
    /// attack (see rule 508.1g). Some objects with this static ability have a triggered
    /// ability that triggers 'when you do' printed in the same paragraph. These abilities are
    /// linked." A static ability of the battlefield: as its creature is declared as an
    /// attacker, its controller chooses whether to exert it, so that it doesn't untap during
    /// their next untap step ([CR 701.43a]). `linked` names the face's own "when you do"
    /// ability, written with [`crate::Trigger::REFLEXIVE`], which triggers as the creature is
    /// exerted. Glorybringer, Combat Celebrant, Ahn-Crop Champion and Earthshaker Khenra have
    /// it.
    ///
    /// [CR 701.43a]: https://yawgatog.com/resources/magic-rules/#R70143a
    /// [CR 701.43d]: https://yawgatog.com/resources/magic-rules/#R70143d
    pub const fn exert(linked: Option<AbilityIx>) -> Ability {
        Ability {
            of_kind: OfKind::Exert(linked),
            zones: ZoneSet::BATTLEFIELD,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// "If this creature hasn't been exerted this turn, you may exert it as it attacks.": an
    /// exert ability ([`Ability::exert`]) that is not offered while its creature is exerted, as
    /// Combat Celebrant's in the additional combat phase it made.
    ///
    /// # Panics
    ///
    /// If this is not an exert ability.
    #[must_use]
    pub const fn if_not_exerted_this_turn(self) -> Ability {
        assert!(
            self.is_exert(),
            "only exert is limited by having been exerted"
        );
        Ability {
            limit: Limit::OnceEachTurn,
            ..self
        }
    }

    /// Of an exert ability ([`Ability::exert`]), its linked "when you do" ability, if it has
    /// one; `None` for any other ability.
    pub const fn exert_linked(&self) -> Option<Option<AbilityIx>> {
        if let OfKind::Exert(linked) = self.of_kind {
            Some(linked)
        } else {
            None
        }
    }

    /// The face's linked "When you do" ability that the choice this ability offers makes
    /// trigger: exert's ([`Ability::exert`]), or the one of a permanent that may enter as a
    /// copy ([`crate::Rewrite::EnterAsCopy`]), or that exiles one instead
    /// ([`crate::Rewrite::ExileThenTrigger`]). `None` for an ability with no such link.
    pub const fn when_you_do(&self) -> Option<AbilityIx> {
        if let Some(linked) = self.exert_linked() {
            return linked;
        }
        if let Some(replacement) = self.replacement() {
            if let crate::Rewrite::EnterAsCopy { when_you_do, .. } = replacement.rewrite {
                return when_you_do;
            }
            if let crate::Rewrite::ExileThenTrigger(then) = replacement.rewrite {
                return Some(then);
            }
        }
        None
    }

    /// Whether this is an exert ability ([`Ability::exert`]).
    pub const fn is_exert(&self) -> bool {
        matches!(self.of_kind, OfKind::Exert(_))
    }
}
