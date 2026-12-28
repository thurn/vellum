// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.Agent, John Walker {3}{W/B}
//! Legendary Creature — Human Soldier Hero, 3/2
//!
//! When U.S.Agent enters, create a colorless Equipment artifact token named Sturdy Shield with
//! "Equipped creature gets +1/+2" and equip {2}. Attach it to U.S.Agent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static STURDY_SHIELD: CardDef = Token::SturdyShield
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::equip(ManaCost::generic(2)),
    ])
    .card();
pub static CARD: CardDef = Printed::USAgentJohnWalker
    .abilities(&[when_enters(&sequence(&[
        create_tokens(you(), &STURDY_SHIELD, 1),
        attach(those(), this()),
    ]))])
    .card()
    .creating(&[&STURDY_SHIELD]);
