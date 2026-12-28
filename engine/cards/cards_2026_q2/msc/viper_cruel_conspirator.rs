// Generated from the card store by `just card header`: notes go below the end marker.
//! Viper, Cruel Conspirator {1}{B}
//! Legendary Creature — Human Assassin Villain, 2/2
//!
//! {B}: Target creature that's attacking alone gets +1/+1 until end of turn.
//! {B}: Target creature that's attacking alone gains your choice of deathtouch or lifelink until
//! end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature that's attacking alone."
static LONE_ATTACKER: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[creature(), Filter::AttackingAlone]),
);

pub static CARD: CardDef = Printed::ViperCruelConspirator
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}")))
            .target(&LONE_ATTACKER)
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{B}")))
            .target(&LONE_ATTACKER)
            .effect(&modify_by_choice(
                target(),
                &[
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
