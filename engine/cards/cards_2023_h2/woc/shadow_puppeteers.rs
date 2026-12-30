// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Puppeteers {6}{U}
//! Creature — Faerie Wizard, 4/4
//!
//! Flying, ward {2}
//! When this creature enters, create two 1/1 black Faerie Rogue creature tokens with flying.
//! Whenever a creature you control with flying attacks, you may have it become a red Dragon with
//! base power and toughness 4/4 in addition to its other colors and types until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Shadow Puppeteers
static FAERIE_ROGUE: CardDef = Token::FaerieRogueToken.keywords(Keywords::FLYING).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::FLYING),
    ])),
);

pub static CARD: CardDef = Printed::ShadowPuppeteers
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        when_enters(&create_tokens(you(), &FAERIE_ROGUE, 2)),
        Ability::triggered(&TRIGGER_1).effect(&may(
            you(),
            &modify(
                that_card(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddColors(Colors::RED),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Dragon),
                ],
                Duration::EndOfTurn,
            ),
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&FAERIE_ROGUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
