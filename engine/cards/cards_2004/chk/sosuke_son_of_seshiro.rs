// Generated from the card store by `just card header`: notes go below the end marker.
//! Sosuke, Son of Seshiro {2}{G}{G}
//! Legendary Creature — Snake Warrior, 3/4
//!
//! Other Snake creatures you control get +1/+0.
//! Whenever a Warrior you control deals combat damage to a creature, destroy that creature at end
//! of combat.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SosukeSonOfSeshiro
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Snake),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Warrior),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&delay(2)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(that_card())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
