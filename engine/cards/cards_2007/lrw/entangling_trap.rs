// Generated from the card store by `just card header`: notes go below the end marker.
//! Entangling Trap {1}{W}
//! Enchantment
//!
//! Whenever you clash, tap target creature an opponent controls. If you won, that creature doesn't
//! untap during its controller's next untap step. (This ability triggers after the clash ends.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EntanglingTrap
    .abilities(&[Ability::triggered(&Trigger::clashes(Players::You))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(if_you_win_the_clash(), &skip_next_untap(target())),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
