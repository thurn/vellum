// Generated from the card store by `just card header`: notes go below the end marker.
//! Incandescent Soulstoke {2}{R}
//! Creature — Elemental Shaman, 2/2
//!
//! Other Elemental creatures you control get +1/+1.
//! {1}{R}, {T}: You may put an Elemental creature card from your hand onto the battlefield. That
//! creature gains haste until end of turn. Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread b21f5fdc9a45, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncandescentSoulstoke
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elemental),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP])).effect(&sequence(&[
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Subtype(Subtype::Elemental),
                        ]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
