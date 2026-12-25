// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonardo da Vinci {2}{U}
//! Legendary Creature — Human Artificer, 3/3
//!
//! {3}{U}{U}: Until end of turn, Thopters you control have base power and toughness X/X, where X is
//! the number of cards in your hand.
//! {2}{U}, {T}: Draw a card, then discard a card. If the discarded card was an artifact card, exile
//! it from your graveyard. If you do, create a token that's a copy of it, except it's a 0/2 Thopter
//! artifact creature with flying in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARDS_IN_HAND: Amount = Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any));

pub static CARD: CardDef = Printed::LeonardoDaVinci
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{U}{U}")))
            .where_x()
            .effect(&modify(
                permanents(Filter::All(&[Filter::Subtype(Subtype::Thopter), yours()])),
                &[Modification::SetBasePt(&CARDS_IN_HAND, &CARDS_IN_HAND)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP])).effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            if_then(
                Condition::Is(those(), Filter::Types(Types::ARTIFACT)),
                &sequence(&[
                    exile(those()),
                    if_then(
                        if_you_do(),
                        &create_copy_except(you(), those(), ExceptIx::new(0)),
                    ),
                ]),
            ),
        ])),
    ])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(0, 2),
        CopyChange::AddSubtype(Subtype::Thopter),
        CopyChange::AddCardTypes(Types::ARTIFACT.union(Types::CREATURE)),
        CopyChange::AddKeywords(Keywords::FLYING),
    ])])
    .card();
