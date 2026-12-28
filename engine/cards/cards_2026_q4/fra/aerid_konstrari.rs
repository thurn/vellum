// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerid Konstrari {1}{R}{G}{G}
//! Legendary Creature — Elder Sphinx, 5/4
//!
//! Flying
//! When Aerid Konstrari enters or dies, create a Heartwood token. (It's a red and green artifact
//! with "{T}: Add {R} or {G}.")
//! {6}: Create a Heartwood token. Then Aerid Konstrari gets +X/+0 until end of turn, where X is the
//! number of artifacts you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::HEARTWOOD;
static JOINED_EFFECT_0: Effect = create_tokens(you(), &HEARTWOOD, 1);

pub static CARD: CardDef = Printed::AeridKonstrari
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{6}")))
            .where_x()
            .effect(&sequence(&[
                create_tokens(you(), &HEARTWOOD, 1),
                modify(
                    this(),
                    &[Modification::plus_pt_by(
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]))),
                        &Amount::Fixed(0),
                    )],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::StopThen])])
    .card()
    .creating(&[&HEARTWOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
