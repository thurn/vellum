// Generated from the card store by `just card header`: notes go below the end marker.
//! Composer of Spring {1}{G}
//! Creature — Satyr Bard, 1/3
//!
//! Constellation — Whenever an enchantment you control enters, you may put a land card from your
//! hand onto the battlefield tapped. If you control six or more enchantments, instead you may put a
//! creature or land card from your hand onto the battlefield tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static CONSTELLATION: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
);
const SIX_ENCHANTMENTS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(6),
);
static TAPPED: PutOnto = PutOnto {
    tapped: true,
    ..onto_battlefield(those())
};

const fn may_put(filter: Filter) -> [Effect; 2] {
    [
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &Players::You, filter),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&TAPPED),
    ]
}

static PUT_LAND: [Effect; 2] = may_put(Filter::Types(Types::LAND));
static PUT_CREATURE_OR_LAND: [Effect; 2] = may_put(Filter::AnyOf(&[
    Filter::Types(Types::CREATURE),
    Filter::Types(Types::LAND),
]));

pub static CARD: CardDef = Printed::ComposerOfSpring
    .abilities(&[Ability::triggered(&CONSTELLATION).effect(&if_else(
        SIX_ENCHANTMENTS,
        &sequence(&PUT_CREATURE_OR_LAND),
        &sequence(&PUT_LAND),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
