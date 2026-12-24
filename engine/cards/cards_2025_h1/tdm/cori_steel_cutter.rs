// Generated from the card store by `just card header`: notes go below the end marker.
//! Cori-Steel Cutter {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has trample and haste.
//! Flurry — Whenever you cast your second spell each turn, create a 1/1 white Monk creature token
//! with prowess. You may attach this Equipment to it. (Whenever you cast a noncreature spell, the
//! token gets +1/+1 until end of turn.)
//! Equip {1}{R}
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MONK: CardDef = Token::MonkToken.abilities(&[Ability::prowess()]).card();

pub static CARD: CardDef = Printed::CoriSteelCutter
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
            ],
        }),
        Ability::triggered(&Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)))
            .effect(&sequence(&[
                create_tokens(you(), &MONK, 1),
                may(you(), &attach(this(), those())),
            ])),
        Ability::equip(mana("{1}{R}")),
    ])
    .flavor_words(&[FlavorWord::new(1, "Flurry")])
    .card()
    .creating(&[&MONK]);
