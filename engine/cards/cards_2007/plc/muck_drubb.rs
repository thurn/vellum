// Generated from the card store by `just card header`: notes go below the end marker.
//! Muck Drubb {3}{B}{B}
//! Creature — Beast, 3/3
//!
//! Flash
//! When this creature enters, change the target of target spell that targets only a single creature
//! to this creature.
//! Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TARGETS_SINGLE_CREATURE: Filter = Filter::Targets {
    what: &Recipients::Permanents(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Types(Types::CREATURE),
    }),
    only: true,
};

pub static CARD: CardDef = Printed::MuckDrubb
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Spell, TARGETS_SINGLE_CREATURE))
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeAllTo(this()),
            })),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{2}{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
