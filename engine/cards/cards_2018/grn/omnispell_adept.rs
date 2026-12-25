// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnispell Adept {4}{U}
//! Creature — Human Wizard, 3/4
//!
//! {2}{U}, {T}: You may cast an instant or sorcery spell from your hand without paying its mana
//! cost.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OmnispellAdept
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP])).effect(&may_cast_on(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            &CastTerms::FREE.spells(&Filter::AnyOf(&[
                Filter::Types(Types::INSTANT),
                Filter::Types(Types::SORCERY),
            ])),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ADEPT: &str = Card::OmnispellAdept;
    const GIANT: &str = Card::BonecrusherGiant;

    /// Bonecrusher Giant is a creature card, but cast as Stomp it is an instant spell, so the
    /// offer is to decline or to cast Stomp.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a creature card's instant face is offered as an instant spell")
                .interaction(&[GIANT])
                .battlefield(P0, &[ADEPT, Card::Island, Card::Island, Card::Island])
                .hand(P0, &[GIANT])
                .actions(&[
                    ME.activates(ADEPT, 0),
                    Resolve,
                    ME.deciding(DecisionKind::CastOffer, 2),
                    ME.answers(
                        DecisionKind::CastOffer,
                        Pick::Cast {
                            card: GIANT,
                            face: FaceIx::BACK,
                            costs: Castings::NONE,
                        },
                    ),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(18),
                    ME.has(Zone::Exile, GIANT, 1),
                ]),
        ];
}
