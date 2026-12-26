// Generated from the card store by `just card header`: notes go below the end marker.
//! Mythos of Illuna {2}{U}{U}
//! Sorcery
//!
//! Create a token that's a copy of target permanent. If {R}{G} was spent to cast this spell,
//! instead create a token that's a copy of that permanent, except the token has "When this token
//! enters, if it's a creature, it fights up to one target creature you don't control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MythosOfIlluna
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&if_else(
            Condition::SpentMana(mana("{R}{G}")),
            &create_copy_except(you(), target(), ExceptIx::new(0)),
            &create_copy(you(), target()),
        ))])
    .grants(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Is(this(), creature()))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Not(&yours())]),
        ))
        .effect(&fight(this(), target()))])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .card();
