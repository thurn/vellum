// Generated from the card store by `just card header`: notes go below the end marker.
//! Doctor Doom {4}{B}{B}
//! Legendary Creature — Human Scientist Villain, 3/3
//!
//! When Doctor Doom enters, create two 3/3 colorless Robot Villain artifact creature tokens named
//! Doombot.
//! As long as you control an artifact creature or a Plan, Doctor Doom has indestructible.
//! At the beginning of your end step, you draw a card and lose 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Doctor Doom
static DOOMBOT: CardDef = Token::Doombot.card();

pub static CARD: CardDef = Printed::DoctorDoom
    .abilities(&[
        when_enters(&create_tokens(you(), &DOOMBOT, 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::All(&[
                                Filter::Types(Types::ARTIFACT),
                                Filter::Types(Types::CREATURE),
                            ]),
                            Filter::Subtype(Subtype::Plan),
                        ]),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(2).says_you_at(&[0]).joined(&[Join::And])])
    .card()
    .creating(&[&DOOMBOT]);
