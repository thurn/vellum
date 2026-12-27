// Generated from the card store by `just card header`: notes go below the end marker.
//! Profane Procession {1}{W}{B}
//! Legendary Enchantment
//!
//! {3}{W}{B}: Exile target creature. Then if there are three or more cards exiled with Profane
//! Procession, transform it.
//!
//! Tomb of the Dusk Rose
//! Legendary Land
//!
//! (Transforms from Profane Procession.)
//! {T}: Add one mana of any color.
//! {2}{W}{B}, {T}: Put a creature card exiled with this permanent onto the battlefield under your
//! control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THREE_EXILED: Condition = Condition::Compare(
    Amount::Count(&matching(&exiled_with_this(), nontoken())),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

const EXILED_CREATURE_CARD: Objects = matching(&exiled_with_this(), creature());

pub static CARD: CardDef = card_with_shape(
    Card::ProfaneProcession,
    PrintedShape::ProfaneProcession,
    &[
        Printed::ProfaneProcession.abilities(&[Ability::activated(Cost::mana(mana("{3}{W}{B}")))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                exile_linked(target()),
                if_then(THREE_EXILED, &transform(this())),
            ]))]),
        Printed::TombOfTheDuskRose.abilities(&[
            Ability::tap_for_mana(ManaSet::any_color(1)),
            Ability::activated(Cost::of(mana("{2}{W}{B}"), &[CostPart::TAP])).effect(&sequence(&[
                choose(
                    you(),
                    EXILED_CREATURE_CARD,
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
            ])),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
