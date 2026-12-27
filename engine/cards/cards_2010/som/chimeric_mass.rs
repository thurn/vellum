// Generated from the card store by `just card header`: notes go below the end marker.
//! Chimeric Mass {X}
//! Artifact
//!
//! This artifact enters with X charge counters on it.
//! {1}: Until end of turn, this artifact becomes a Construct artifact creature with "This
//! creature's power and toughness are each equal to the number of charge counters on it."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChimericMass
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::X,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Construct),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::Name), (2, Reference::It)]),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::SetBasePt(
            &Amount::Counters(Objects::This, CounterKind::Charge),
            &Amount::Counters(Objects::This, CounterKind::Charge),
        )],
    })])
    .card();
