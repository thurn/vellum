// Generated from the card store by `just card header`: notes go below the end marker.
//! Kamahl, Fist of Krosa {4}{G}{G}
//! Legendary Creature — Human Druid, 4/3
//!
//! {G}: Target land becomes a 1/1 creature until end of turn. It's still a land.
//! {2}{G}{G}{G}: Creatures you control get +3/+3 and gain trample until end of turn.
// End of the generated card header.
// Provisional (unread bdb883ddc604, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamahlFistOfKrosa
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                        Modification::AddTypes(Types::CREATURE),
                    ],
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::mana(mana("{2}{G}{G}{G}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
