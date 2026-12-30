// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Vantress {2}{U}{U}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, choose up to one other target enchantment or artifact. If
//! you're the monarch, you may create a token that's a copy of it. If you're not the monarch, you
//! may have this enchantment become a copy of it, except it has this ability.
// End of the generated card header.

use crate::prelude::*;

const MONARCH: Condition = Condition::Holds(Players::You, PlayerDesignation::Monarch);

/// "At the beginning of your upkeep, choose up to one other target enchantment or artifact ...".
/// The copy of this permanent keeps this ability, so the face also lists it in its grants.
const UPKEEP: Ability = Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
    .target(
        &TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT.union(Types::ARTIFACT)),
        )
        .other(),
    )
    .effect(&sequence(&[
        if_then(MONARCH, &may(you(), &create_copy(you(), target()))),
        if_then(
            Condition::Not(&MONARCH),
            &may(
                you(),
                &become_copy_except(this(), target(), ExceptIx::new(0)),
            ),
        ),
    ]));

pub static CARD: CardDef = Printed::CourtOfVantress
    .abilities(&[when_enters(&become_monarch(you())), UPKEEP])
    .grants(&[UPKEEP])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
