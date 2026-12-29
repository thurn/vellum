// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironwill Forger {3}{W}
//! Creature — Orc Artificer, 3/3
//!
//! Lieutenant — At the beginning of combat on your turn, if you control your commander, target
//! nonlegendary creature you control gains myriad until end of turn. (Whenever it attacks, for each
//! opponent other than defending player, you may create a token copy that's tapped and attacking
//! that player or a planeswalker they control. Exile the tokens at end of combat.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronwillForger
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&YOU_CONTROL_YOUR_COMMANDER)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                    creature(),
                    yours(),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[Ability::myriad()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
