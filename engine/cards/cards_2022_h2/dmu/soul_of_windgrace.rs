// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of Windgrace {1}{B}{R}{G}
//! Legendary Creature — Cat Avatar, 5/4
//!
//! Whenever Soul of Windgrace enters or attacks, you may put a land card from a graveyard onto the
//! battlefield tapped under your control.
//! {G}, Discard a land card: You gain 3 life.
//! {1}{R}, Discard a land card: Draw a card.
//! {2}{B}, Discard a land card: Soul of Windgrace gains indestructible until end of turn. Tap it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
static PAIRED_EFFECT_0: Effect = may(
    you(),
    &sequence(&[
        choose(
            you(),
            cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::LAND),
            ),
            Prompt::new(Purpose::Choose).most(1),
        ),
        put_onto_battlefield(&PutOnto {
            tapped: true,
            ..onto_battlefield_under(those(), Players::You)
        }),
    ]),
);

pub static CARD: CardDef = Printed::SoulOfWindgrace
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::activated(Cost::of(
            mana("{G}"),
            &[CostPart::discard(Filter::Types(Types::LAND))],
        ))
        .effect(&gain_life(you(), 3)),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::discard(Filter::Types(Types::LAND))],
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::discard(Filter::Types(Types::LAND))],
        ))
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
    ])
    .wordings(&[Wording::of(4).refers(&[(1, Reference::It)])])
    .card();
