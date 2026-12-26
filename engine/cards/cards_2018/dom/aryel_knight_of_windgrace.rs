// Generated from the card store by `just card header`: notes go below the end marker.
//! Aryel, Knight of Windgrace {2}{W}{B}
//! Legendary Creature — Human Knight, 4/4
//!
//! Vigilance
//! {2}{W}, {T}: Create a 2/2 white Knight creature token with vigilance.
//! {B}, {T}, Tap X untapped Knights you control: Destroy target creature with power X or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Aryel, Knight of Windgrace
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::AryelKnightOfWindgrace
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &KNIGHT,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[
                CostPart::TAP,
                CostPart::tap_x(Filter::All(&[Filter::Subtype(Subtype::Knight), yours()])),
            ],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                creature(),
                Filter::stat(Stat::Power, Comparison::AtMost, StatValue::X),
            ]),
        ))
        .effect(&destroy(target())),
    ])
    .card()
    .creating(&[&KNIGHT]);
