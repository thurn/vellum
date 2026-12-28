// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindle the Inner Flame {3}{R}
//! Kindred Sorcery — Elemental
//!
//! Create a token that's a copy of target creature you control, except it has haste and "At the
//! beginning of the end step, sacrifice this token."
//! Flashback—{1}{R}, Behold three Elementals. (You may cast this card from your graveyard for its
//! flashback cost. Then exile it. To behold an Elemental, choose an Elemental you control or reveal
//! an Elemental card from your hand.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KindleTheInnerFlame
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&create_copy_except(you(), target(), ExceptIx::new(0)))])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .excepts(&[CopyException(&[
        CopyChange::AddKeywords(Keywords::HASTE),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{R}"),
        parts: &[CostPart::behold_n(&Filter::Subtype(Subtype::Elemental), 3)],
    }])
    .card();
