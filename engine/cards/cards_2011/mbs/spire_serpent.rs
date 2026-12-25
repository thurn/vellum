// Generated from the card store by `just card header`: notes go below the end marker.
//! Spire Serpent {4}{U}
//! Creature — Serpent, 3/5
//!
//! Defender
//! Metalcraft — As long as you control three or more artifacts, this creature gets +2/+2 and can
//! attack as though it didn't have defender.
// End of the generated card header.
// Provisional (unread b21ee73afce9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpireSerpent
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&attack_despite_defender(Objects::This))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
