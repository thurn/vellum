// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Anomaly
//! Land
//!
//! {T}: Add {C}.
//! {3}{G}, {T}, Sacrifice this land: Mill four cards. You may put a permanent card from among them
//! into your hand. Create a tapped Planet land token named New Planet with "{T}: Add one mana of
//! any color."
// End of the generated card header.
// Provisional (unread 2232f6881219, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Temporal Anomaly
static NEW_PLANET: CardDef = Token::NewPlanet
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

pub static CARD: CardDef = Printed::TemporalAnomaly
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{3}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&sequence(&[
            sequence(&[
                mill(you(), 4),
                may_choose(
                    you(),
                    Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
            create_tapped_tokens(you(), &NEW_PLANET, 1),
        ])),
    ])
    .card()
    .creating(&[&NEW_PLANET]);
