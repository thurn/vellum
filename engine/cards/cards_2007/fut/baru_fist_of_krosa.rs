// Generated from the card store by `just card header`: notes go below the end marker.
//! Baru, Fist of Krosa {3}{G}{G}
//! Legendary Creature — Human Druid, 4/4
//!
//! Whenever a Forest enters, green creatures you control get +1/+1 and gain trample until end of
//! turn.
//! Grandeur — Discard another card named Baru, Fist of Krosa: Create an X/X green Wurm creature
//! token, where X is the number of lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

static WURM: CardDef = unprinted_token(
    "Wurm Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Wurm]),
    Colors::GREEN,
    Some((0, 0)),
)
.abilities(&[Ability::sized_by_x()])
.card();

static SIZED_WURM: SizedTokens = SizedTokens {
    player: you(),
    token: &WURM,
    count: Amount::Fixed(1),
    size: Amount::Count(&permanents(Filter::All(&[land(), yours()]))),
};

const FOREST_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::Subtype(Subtype::Forest)),
);

pub static CARD: CardDef = Printed::BaruFistOfKrosa
    .abilities(&[
        Ability::triggered(&FOREST_ENTERS).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::GREEN),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Named(
            "Baru, Fist of Krosa",
        ))]))
        .effect(&Effect::CreateSizedTokens(&SIZED_WURM)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Grandeur")])
    .card()
    .creating(&[&WURM]);
