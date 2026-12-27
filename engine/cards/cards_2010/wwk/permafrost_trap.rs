// Generated from the card store by `just card header`: notes go below the end marker.
//! Permafrost Trap {2}{U}{U}
//! Instant — Trap
//!
//! If an opponent had a green creature enter the battlefield under their control this turn, you may
//! pay {U} rather than pay this spell's mana cost.
//! Tap up to two target creatures. Those creatures don't untap during their controller's next untap
//! step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PermafrostTrap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .casting(&[CastingOption::alternative_if(
        &Condition::EnteredThisTurnUnder {
            players: Players::EachOpponent,
            filter: &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ]),
            another: false,
        },
        mana("{U}"),
        &[],
    )])
    .card();
