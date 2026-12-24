// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Warmaster {1}{G}
//! Creature — Elf Warrior, 2/2
//!
//! Whenever one or more other Elves you control enter, create a 1/1 green Elf Warrior creature
//! token. This ability triggers only once each turn.
//! {5}{G}{G}: Elves you control get +2/+2 and gain deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread 6a78c4547ee5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elvish Warmaster
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Whose(&Players::You),
    ])),
)
.batched();
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::ElvishWarmaster
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &ELF_WARRIOR, 1)),
        Ability::activated(Cost::mana(mana("{5}{G}{G}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elf),
            ])),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&ELF_WARRIOR]);
