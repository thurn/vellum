// Generated from the card store by `just card header`: notes go below the end marker.
//! Wreck and Rebuild {1}{R}{G}
//! Sorcery
//!
//! Choose one —
//! • Destroy target artifact or enchantment.
//! • Mill five cards, then you may put a land card from your graveyard onto the battlefield tapped.
//! Flashback {3}{R}{G}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WreckAndRebuild
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]))],
        ),
        Mode::new(
            &sequence(&[
                mill(you(), 5),
                may_choose(
                    you(),
                    cards_in(Zone::Graveyard, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&vellum_card::PutOnto {
                    tapped: true,
                    ..onto_battlefield(those())
                }),
            ]),
            &[],
        ),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{R}{G}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
