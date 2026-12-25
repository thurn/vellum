// Generated from the card store by `just card header`: notes go below the end marker.
//! Arms Race {3}{R}
//! Enchantment
//!
//! {3}{R}: You may put an artifact card from your hand onto the battlefield. That artifact gains
//! haste. Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmsRace
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{R}"))).effect(&sequence(&[
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::ARTIFACT)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Artifact)),
        (1, Reference::It),
    ])])
    .card();
