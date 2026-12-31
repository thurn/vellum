// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian Trading Post
//! Land
//!
//! If this land would enter, sacrifice an untapped Mountain instead. If you do, put this land onto
//! the battlefield. If you don't, put it into its owner's graveyard.
//! {T}: Add {C}{R}.
//! {1}, {T}: This land deals 1 damage to target attacking creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalduvianTradingPost
    .abilities(&[
        Ability::replacing(&Replacement::enters_unless(&CostPart::sacrifice(
            Filter::All(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Not(&Filter::Tapped),
            ]),
        ))),
        Ability::mana_of(
            Cost::TAP,
            &[Term::of(ManaColor::Colorless, 1), Term::one(ManaColor::Red)],
        ),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
