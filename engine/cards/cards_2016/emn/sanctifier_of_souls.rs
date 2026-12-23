// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctifier of Souls {3}{W}
//! Creature — Human Cleric, 2/3
//!
//! Whenever another creature you control enters, this creature gets +1/+1 until end of turn.
//! {2}{W}, Exile a creature card from your graveyard: Create a 1/1 white Spirit creature token with
//! flying.
// End of the generated card header.
// Phase draft 0537a0c33ee7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Sanctifier of Souls
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SanctifierOfSouls
    .abilities(&[
        Ability::triggered(&TRIGGER_1).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{2}{W}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
