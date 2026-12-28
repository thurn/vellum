// Generated from the card store by `just card header`: notes go below the end marker.
//! Panoptic Mirror {5}
//! Artifact
//!
//! Imprint — {X}, {T}: You may exile an instant or sorcery card with mana value X from your hand.
//! At the beginning of your upkeep, you may copy a card exiled with this artifact. If you do, you
//! may cast the copy without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PanopticMirror
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .effect(&sequence(&[
                may_choose(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[instant_or_sorcery(), mana_value_is_x()]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile_linked(those()),
            ]))
            .imprint(),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_choose(
                you(),
                exiled_with_this(),
                Prompt::new(Purpose::Choose).most(1),
            ),
            may_cast_copy_free(Players::You, those()),
        ])),
    ])
    .card();
