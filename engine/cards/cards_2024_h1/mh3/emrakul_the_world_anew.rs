// Generated from the card store by `just card header`: notes go below the end marker.
//! Emrakul, the World Anew {12}
//! Legendary Creature — Eldrazi, 12/12
//!
//! When you cast this spell, gain control of all creatures target player controls.
//! Flying, protection from spells and from permanents that were cast this turn
//! When Emrakul leaves the battlefield, sacrifice all creatures you control.
//! Madness—Pay six {C}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Protection from spells and from permanents that were cast this turn."
static PROTECTION: LayerSpec = LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[
        Modification::AddProtection(Protection::From(SourceClass::Spells)),
        Modification::AddProtection(Protection::From(SourceClass::PermanentsCastThisTurn)),
    ],
};

pub static CARD: CardDef = Printed::EmrakulTheWorldAnew
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::Madness(mana("{C}{C}{C}{C}{C}{C}"))])
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::player())
            .effect(&modify(
                permanents_controlled_by(&target_player(), creature()),
                &[Modification::Control],
                Duration::Indefinite,
            )),
        Ability::static_ability(&PROTECTION),
        Ability::triggered(&Trigger::LEAVES).effect(&sacrifice(permanents(creature_you_control()))),
        Ability::madness(),
    ])
    .card();
