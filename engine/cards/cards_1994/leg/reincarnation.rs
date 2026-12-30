// Generated from the card store by `just card header`: notes go below the end marker.
//! Reincarnation {1}{G}{G}
//! Instant
//!
//! Choose target creature. When that creature dies this turn, return a creature card from its
//! owner's graveyard to the battlefield under the control of that creature's owner.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OWNER: Players = Players::OwnerOf(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::Reincarnation
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&delay_with(1, target())),
        Ability::triggered(&Trigger::carried_dies_this_turn()).effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &OWNER, creature()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), OWNER)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // P1's creature dies; P0 picks a different creature card in P1's graveyard, which P1
        // then controls.
        Scenario::new("Reincarnation returns a card of the dead creature's owner to that owner")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Mountain,
                    Prop::GreenCreature,
                ],
            )
            .hand(P0, &[Card::Reincarnation, Card::LightningBolt])
            .battlefield(P1, &[Prop::Vanilla])
            .graveyard(P1, &[Prop::Flier])
            .actions(&[
                ME.casts(Card::Reincarnation),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.picks(Prop::Flier),
                THEM.controls(Prop::Flier, 1),
                ME.controls(Prop::Flier, 0),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
