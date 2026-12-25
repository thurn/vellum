// Generated from the card store by `just card header`: notes go below the end marker.
//! Kemba, Kha Enduring {1}{W}
//! Legendary Creature — Cat Cleric, 2/2
//!
//! Whenever Kemba or another Cat you control enters, attach up to one target Equipment you control
//! to that creature.
//! Equipped creatures you control get +1/+1.
//! {3}{W}{W}: Create a 2/2 white Cat creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Kemba, Kha Enduring
static CAT: CardDef = Token::CatToken.card();

const CAT_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Cat),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KembaKhaEnduring
    .abilities(&[
        Ability::triggered(&CAT_ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&attach(target(), Objects::TriggeredOn)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Equipped,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{3}{W}{W}"))).effect(&create_tokens(you(), &CAT, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&CAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
