// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Bonds {1}{W}
//! Enchantment
//!
//! Whenever a nontoken creature you control enters, you may pay {W}. If you do, create a 1/1 white
//! Spirit creature token with flying.
//! {1}{W}, Sacrifice a Spirit: Target non-Spirit creature gains indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread 2153be9b7c6c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spirit Bonds
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SpiritBonds
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may_pay(you(), mana("{W}")),
            if_then(if_you_do(), &create_tokens(you(), &SPIRIT, 1)),
        ])),
        Ability::activated(Cost::of(
            mana("{1}{W}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Spirit))],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Spirit)),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&SPIRIT]);
