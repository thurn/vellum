// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystalline Resonance {2}{U}
//! Enchantment
//!
//! Whenever you cycle a card, you may have this enchantment become a copy of another target
//! permanent until your next turn, except it has this ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystallineResonance
    .abilities(&[Ability::triggered(
        &const { Trigger::cycles(Players::You, vellum_card::Subject::A(Filter::Any)) },
    )
    .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
    .effect(&may(
        you(),
        &Effect::BecomeCopy {
            objects: this(),
            of: target(),
            except: Some(ExceptIx::new(0)),
            duration: Duration::UntilYourNextTurn,
        },
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[Ability::triggered(
        &const { Trigger::cycles(Players::You, vellum_card::Subject::A(Filter::Any)) },
    )
    .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
    .effect(&may(
        you(),
        &Effect::BecomeCopy {
            objects: this(),
            of: target(),
            except: Some(ExceptIx::new(0)),
            duration: Duration::UntilYourNextTurn,
        },
    ))])
    .card();
