// Generated from the card store by `just card header`: notes go below the end marker.
//! Down in the Valley {2}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
//! II — This Saga gains "Landfall — Whenever a land you control enters, create a 1/1 green Elf
//! creature token."
//! III, IV — Elves you control get +1/+0 and gain vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static ELF: CardDef = Token::ElfToken.card();

const LAND_YOU_CONTROL: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DownInTheValley
    .abilities(&[
        Ability::chapter(1).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
        Ability::chapter(2).effect(&modify(
            this(),
            &[Modification::grant(0)],
            Duration::Indefinite,
        )),
        Ability::chapters::<3, 4>().effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elf),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .grants(&[Ability::triggered(&LAND_YOU_CONTROL)
        .landfall()
        .effect(&create_tokens(you(), &ELF, 1))])
    .card()
    .creating(&[&ELF]);
