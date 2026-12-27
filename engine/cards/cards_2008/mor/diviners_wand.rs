// Generated from the card store by `just card header`: notes go below the end marker.
//! Diviner's Wand {3}
//! Kindred Artifact — Wizard Equipment
//!
//! Equipped creature has "Whenever you draw a card, this creature gets +1/+1 and gains flying until
//! end of turn" and "{4}: Draw a card."
//! Whenever a Wizard creature enters, you may attach this Equipment to it.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Wizard),
    ])),
);

pub static CARD: CardDef = Printed::DivinersWand
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0), Modification::grant(1)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &attach(this(), that_card()))),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .grants(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{4}"))).effect(&draw(you(), 1)),
    ])
    .card();
