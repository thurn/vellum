// Generated from the card store by `just card header`: notes go below the end marker.
//! Go-Shintai of Life's Origin {3}{G}
//! Legendary Enchantment Creature — Shrine, 3/4
//!
//! {W}{U}{B}{R}{G}, {T}: Return target enchantment card from your graveyard to the battlefield.
//! Whenever Go-Shintai of Life's Origin or another nontoken Shrine you control enters, create a 1/1
//! colorless Shrine enchantment creature token.
// End of the generated card header.
// Provisional (unread e12a39dcf118, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Go-Shintai of Life's Origin
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Shrine),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static SHRINE: CardDef = Token::ShrineToken.card();

pub static CARD: CardDef = Printed::GoShintaiOfLifesOrigin
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}{U}{B}{R}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SHRINE, 1)),
    ])
    .card()
    .creating(&[&SHRINE]);
