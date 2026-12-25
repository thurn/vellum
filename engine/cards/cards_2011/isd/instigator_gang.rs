// Generated from the card store by `just card header`: notes go below the end marker.
//! Instigator Gang {3}{R}
//! Creature — Human Werewolf, 2/3
//!
//! Attacking creatures you control get +1/+0.
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Wildblood Pack
//! Creature — Werewolf, 5/5
//!
//! Trample
//! Attacking creatures you control get +3/+0.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread 25885018f330, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InstigatorGang,
    PrintedShape::InstigatorGang,
    &[
        Printed::InstigatorGang.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Attacking,
                ])),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 0)],
            }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ))
                .effect(&transform(this())),
        ]),
        Printed::WildbloodPack
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Attacking,
                    ])),
                    condition: None,
                    modifications: &[Modification::ModifyPt(3, 0)],
                }),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                    .only_if(&Condition::Compare(
                        Amount::Most(
                            Players::EachPlayer,
                            &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
                        ),
                        Comparison::AtLeast,
                        Amount::Fixed(2),
                    ))
                    .effect(&transform(this())),
            ]),
    ],
);
