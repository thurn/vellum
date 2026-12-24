// Generated from the card store by `just card header`: notes go below the end marker.
//! Drafna, Founder of Lat-Nam {1}{U}
//! Legendary Creature — Human Artificer Advisor, 2/1
//!
//! {1}{U}: Return target artifact you control to its owner's hand.
//! {3}, {T}: Copy target artifact spell you control. (The copy becomes a token.)
// End of the generated card header.
// Provisional (unread 92d39e76d354, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrafnaFounderOfLatNam
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&copy_spell_keeping_targets(target())),
    ])
    .card();
