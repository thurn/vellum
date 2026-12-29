// Generated from the card store by `just card header`: notes go below the end marker.
//! Insatiable Frugivore {3}{B}
//! Creature — Rat Berserker, 2/4
//!
//! When this creature enters, create a Food token, then you may exile three cards from your
//! graveyard. If you do, repeat this process.
//! {3}{B}, Sacrifice X Foods: Creatures you control get +X/+0 and gain menace until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_THREE: CostPart = CostPart::exile(3, Zone::Graveyard, Filter::Any);
static PUMP: [Modification; 2] = [
    Modification::ModifyPtBy {
        power: &Amount::X,
        toughness: &Amount::Fixed(0),
        signs: PtSigns::Plus,
    },
    Modification::AddKeywords(Keywords::MENACE),
];

pub static CARD: CardDef = Printed::InsatiableFrugivore
    .abilities(&[
        when_enters(&Effect::Repeat {
            player: you(),
            body: &sequence(&[
                create_tokens(you(), &crate::tokens::FOOD, 1),
                may_pay_cost(you(), Cost::part(&EXILE_THREE)),
            ]),
            stop: Stop::Unless(&Condition::Did),
        }),
        Ability::activated(Cost::of(
            mana("{3}{B}"),
            &[CostPart::sacrifice_x(Filter::Subtype(Subtype::Food))],
        ))
        .effect(&modify(
            permanents(Filter::All(&[creature(), yours()])),
            &PUMP,
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&crate::tokens::FOOD]);
