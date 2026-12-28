// Generated from the card store by `just card header`: notes go below the end marker.
//! Budoka Gardener {1}{G}
//! Creature — Human Monk, 2/1
//!
//! {T}: You may put a land card from your hand onto the battlefield. If you control ten or more
//! lands, flip this creature.
//!
//! Dokai, Weaver of Life
//! Legendary Creature — Human Monk, 3/3
//!
//! {4}{G}{G}, {T}: Create an X/X green Elemental creature token, where X is the number of lands you
//! control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

static ELEMENTAL: CardDef = unprinted_token(
    "Elemental Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Elemental]),
    Colors::GREEN,
    Some((0, 0)),
)
.abilities(&[Ability::sized_by_x()])
.card();

static SIZED: SizedTokens = SizedTokens {
    player: you(),
    token: &ELEMENTAL,
    count: Amount::Fixed(1),
    size: LANDS,
};

pub static CARD: CardDef = card_with_shape(
    Card::BudokaGardener,
    PrintedShape::BudokaGardener,
    &[
        Printed::BudokaGardener.abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            if_then(
                Condition::Compare(LANDS, Comparison::AtLeast, Amount::Fixed(10)),
                &flip(this()),
            ),
        ]))]),
        Printed::DokaiWeaverOfLife.abilities(&[Ability::activated(Cost::of(
            mana("{4}{G}{G}"),
            &[CostPart::TAP],
        ))
        .effect(&Effect::CreateSizedTokens(&SIZED))]),
    ],
)
.creating(&[&ELEMENTAL]);
