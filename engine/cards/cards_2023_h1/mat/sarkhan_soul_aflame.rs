// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan, Soul Aflame {1}{U}{R}
//! Legendary Creature — Human Shaman, 2/4
//!
//! Dragon spells you cast cost {1} less to cast.
//! Whenever a Dragon you control enters, you may have Sarkhan become a copy of it until end of
//! turn, except its name is Sarkhan, Soul Aflame and it's legendary in addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SarkhanSoulAflame
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Dragon),
            SpellCost::Less(1),
        )),
        Ability::triggered(&TRIGGER_0).effect(&may(
            you(),
            &Effect::BecomeCopy {
                objects: this(),
                of: Objects::TriggeredOn,
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            },
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::Name),
        (4, Reference::It),
        (5, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::Name("Sarkhan, Soul Aflame"),
        CopyChange::WithSupertypes(Supertypes::LEGENDARY),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
