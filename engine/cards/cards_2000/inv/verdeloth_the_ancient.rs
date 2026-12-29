// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdeloth the Ancient {4}{G}{G}
//! Legendary Creature — Treefolk, 4/7
//!
//! Kicker {X} (You may pay an additional {X} as you cast this spell.)
//! Saproling creatures and other Treefolk creatures get +1/+1.
//! When Verdeloth enters, if it was kicked, create X 1/1 green Saproling creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::VerdelothTheAncient
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Saproling),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Treefolk),
                        Filter::Not(&Filter::OneOf(&Objects::This)),
                    ]),
                ]),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&create_tokens_arriving(
                you(),
                &SAPROLING,
                Amount::X,
                Arrival::NONE,
            )),
    ])
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::X,
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&SAPROLING]);
