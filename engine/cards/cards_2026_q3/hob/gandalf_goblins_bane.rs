// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf, Goblins' Bane {2}{R}
//! Legendary Creature — Avatar Wizard, 2/3
//!
//! Whenever you cast a noncreature spell, Gandalf gets +1/+1 until end of turn and deals 1 damage
//! to each opponent.
//!
//! Flameshape {1}{R}
//! Sorcery — Adventure
//!
//! Look at the top two cards of your library and exile them face down. For as long as they remain
//! exiled, you may play them if you control a Wizard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WIZARD: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Wizard),
        Filter::Whose(&Players::You),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = card_with_shape(
    Card::GandalfGoblinsBane,
    PrintedShape::GandalfGoblinsBane,
    &[
        Printed::GandalfGoblinsBane.abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            deal_damage_to(each_opponent(), 1),
        ]))]),
        Printed::Flameshape.abilities(&[Ability::spell().effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: top_of_library(&Players::You, 2),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().only_if(&WIZARD),
            ),
        ]))]),
    ],
);
