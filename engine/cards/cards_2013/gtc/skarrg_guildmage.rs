// Generated from the card store by `just card header`: notes go below the end marker.
//! Skarrg Guildmage {R}{G}
//! Creature — Human Shaman, 2/2
//!
//! {R}{G}: Creatures you control gain trample until end of turn.
//! {1}{R}{G}: Target land you control becomes a 4/4 Elemental creature until end of turn. It's
//! still a land.
// End of the generated card header.
// Provisional (unread 78d5e7798b29, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkarrgGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}{G}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}{R}{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
