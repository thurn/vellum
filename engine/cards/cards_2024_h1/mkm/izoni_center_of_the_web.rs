// Generated from the card store by `just card header`: notes go below the end marker.
//! Izoni, Center of the Web {4}{B}{G}
//! Legendary Creature — Elf Detective, 5/4
//!
//! Menace
//! Whenever Izoni enters or attacks, you may collect evidence 4. If you do, create two 2/1 black
//! and green Spider creature tokens with reach and menace.
//! Sacrifice four tokens: Surveil 2, then draw two cards. You gain 2 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Izoni, Center of the Web
static SPIDER: CardDef = Token::SpiderToken
    .keywords(Keywords::REACH.union(Keywords::MENACE))
    .card();
static PAIRED_EFFECT_1: Effect = sequence(&[
    may_pay_cost(you(), Cost::collect_evidence(4)),
    if_then(if_you_do(), &create_tokens(you(), &SPIDER, 2)),
]);

pub static CARD: CardDef = Printed::IzoniCenterOfTheWeb
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_1),
        whenever_attacks(&PAIRED_EFFECT_1).in_paragraph_before(),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(Filter::Token, 4)]))
            .joined(&[vellum_card::Join::Then, vellum_card::Join::Stop])
            .effect(&sequence(&[
                surveil(you(), 2),
                draw(you(), 2),
                gain_life(you(), 2),
            ])),
    ])
    .card()
    .creating(&[&SPIDER]);
