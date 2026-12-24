// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Fat Chocobo {4}{G}
//! Enchantment Creature — Saga Bird, 4/4
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Wark — Create a 2/2 green Bird creature token with "Whenever a land you control enters, this
//! token gets +1/+0 until end of turn."
//! II, III, IV — Kerplunk — Creatures you control gain trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Summon: Fat Chocobo
static BIRD: CardDef = Token::BirdTokenG
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

pub static CARD: CardDef = Printed::SummonFatChocobo
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &BIRD, 1)),
        Ability::chapters::<2, 4>().effect(&modify(
            permanents(creature_you_control()),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Wark"), FlavorWord::new(1, "Kerplunk")])
    .card()
    .creating(&[&BIRD]);
