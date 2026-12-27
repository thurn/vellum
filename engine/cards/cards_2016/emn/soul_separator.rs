// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Separator {3}
//! Artifact
//!
//! {5}, {T}, Sacrifice this artifact: Exile target creature card from your graveyard. Create a
//! token that's a copy of that card, except it's 1/1, it's a Spirit in addition to its other types,
//! and it has flying. Create a black Zombie creature token with power equal to that card's power
//! and toughness equal to that card's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieTokenBXX.card();

pub static CARD: CardDef = Printed::SoulSeparator
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                yours(),
            ])))
            .effect(&sequence(&[
                exile(target()),
                create_copy_except(you(), target(), ExceptIx::new(0)),
                Effect::Bring(Bring::TokenWithStats {
                    token: &ZOMBIE,
                    from: target(),
                }),
            ])),
    ])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(1, 1),
        CopyChange::AddSubtype(Subtype::Spirit),
        CopyChange::AddKeywords(Keywords::FLYING),
    ])])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
