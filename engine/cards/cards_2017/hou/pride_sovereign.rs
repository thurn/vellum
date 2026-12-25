// Generated from the card store by `just card header`: notes go below the end marker.
//! Pride Sovereign {2}{G}
//! Creature — Cat, 2/2
//!
//! This creature gets +1/+1 for each other Cat you control.
//! {W}, {T}, Exert this creature: Create two 1/1 white Cat creature tokens with lifelink. (An
//! exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread 7091980bf9aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pride Sovereign
static CAT: CardDef = Token::CatToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::PrideSovereign
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Cat),
                    Filter::Whose(&Players::You),
                ])))),
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Cat),
                    Filter::Whose(&Players::You),
                ])))),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP, CostPart::EXERT]))
            .effect(&create_tokens(you(), &CAT, 2)),
    ])
    .card()
    .creating(&[&CAT]);
