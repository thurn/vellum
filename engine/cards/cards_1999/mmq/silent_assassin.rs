// Generated from the card store by `just card header`: notes go below the end marker.
//! Silent Assassin {B}{B}
//! Creature — Human Mercenary Assassin, 2/1
//!
//! {3}{B}: Destroy target blocking creature at end of combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;


pub static CARD: CardDef = Printed::SilentAssassin
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{B}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
            ))
            .effect(&delay_with(1, target())),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(Objects::Carried)),
    ])
    .card();
