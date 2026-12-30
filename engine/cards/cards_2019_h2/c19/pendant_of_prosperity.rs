// Generated from the card store by `just card header`: notes go below the end marker.
//! Pendant of Prosperity {3}
//! Artifact
//!
//! This artifact enters under the control of an opponent of your choice.
//! {2}, {T}: Draw a card, then you may put a land card from your hand onto the battlefield. This
//! artifact's owner draws a card, then that player may put a land card from their hand onto the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This artifact's owner."
const OWNER: Players = Players::OwnerOf(Objects::This);

const fn put_land() -> vellum_card::PutOnto {
    vellum_card::PutOnto {
        objects: Objects::Those,
        under: None,
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }
}

pub static CARD: CardDef = Printed::PendantOfProsperity
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_UNDER_CHOSEN_OPPONENT),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            draw(you(), 1),
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&put_land()),
            draw(OWNER, 1),
            may_choose_hidden(
                OWNER,
                cards_in(Zone::Hand, &OWNER, Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&put_land()),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then, Join::Stop, Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
