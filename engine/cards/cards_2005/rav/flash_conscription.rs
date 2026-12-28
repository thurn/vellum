// Generated from the card store by `just card header`: notes go below the end marker.
//! Flash Conscription {5}{R}
//! Instant
//!
//! Untap target creature and gain control of it until end of turn. That creature gains haste until
//! end of turn. If {W} was spent to cast this spell, the creature gains "Whenever this creature
//! deals combat damage, you gain that much life" until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlashConscription
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::SpentMana(mana("{W}")),
                &modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
            ),
        ]))])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
