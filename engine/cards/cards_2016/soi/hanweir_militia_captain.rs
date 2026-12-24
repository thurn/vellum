// Generated from the card store by `just card header`: notes go below the end marker.
//! Hanweir Militia Captain {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! At the beginning of your upkeep, if you control four or more creatures, transform this creature.
//!
//! Westvale Cult Leader
//! Creature — Human Cleric, */*
//!
//! Westvale Cult Leader's power and toughness are each equal to the number of creatures you
//! control.
//! At the beginning of your end step, create a 1/1 white and black Human Cleric creature token.
// End of the generated card header.
// Provisional (unread 66aedb50dee8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hanweir Militia Captain // Westvale Cult Leader
static HUMAN_CLERIC: CardDef = Token::HumanClericToken.card();

pub static CARD: CardDef =
    card_with_shape(
        Card::HanweirMilitiaCaptain,
        PrintedShape::HanweirMilitiaCaptain,
        &[
            Printed::HanweirMilitiaCaptain.abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::Upkeep,
                Players::You,
            ))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&transform(this()))]),
            Printed::WestvaleCultLeader.abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: &[pt_are(
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                    )],
                }),
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .effect(&create_tokens(you(), &HUMAN_CLERIC, 1)),
            ]),
        ],
    )
    .creating(&[&HUMAN_CLERIC]);
