// Generated from the card store by `just card header`: notes go below the end marker.
//! Raffine, Scheming Seer {W}{U}{B}
//! Legendary Creature — Sphinx Demon, 1/4
//!
//! Flying, ward {1}
//! Whenever you attack, target attacking creature connives X, where X is the number of attacking
//! creatures. (Draw X cards, then discard X cards. Put a +1/+1 counter on that creature for each
//! nonland card discarded this way.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaffineSchemingSeer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Attacking,
            ])))
            .effect(&Effect::Keyword(&KeywordEffect::Connive {
                objects: target(),
                count: Amount::Count(&permanents(Filter::All(&[creature(), Filter::Attacking]))),
            })),
    ])
    .card();
