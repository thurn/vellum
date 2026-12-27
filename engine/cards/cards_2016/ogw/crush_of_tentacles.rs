// Generated from the card store by `just card header`: notes go below the end marker.
//! Crush of Tentacles {4}{U}{U}
//! Sorcery
//!
//! Surge {3}{U}{U} (You may cast this spell for its surge cost if you or a teammate has cast
//! another spell this turn.)
//! Return all nonland permanents to their owners' hands. If this spell's surge cost was paid,
//! create an 8/8 blue Octopus creature token.
// End of the generated card header.

use crate::prelude::*;

use crate::tokens::OCTOPUS;

pub static CARD: CardDef = Printed::CrushOfTentacles
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{3}{U}{U}"))])
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_hand(permanents(Filter::Not(&Filter::Types(Types::LAND)))),
        if_then(
            Condition::Paid(CastingKind::Surge),
            &create_tokens(you(), &OCTOPUS, 1),
        ),
    ]))])
    .card()
    .creating(&[&OCTOPUS]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::OCTOPUS_TOKEN;

    const CRUSH: &str = Card::CrushOfTentacles;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Surge returns a borrowed creature to its owner before making the Octopus")
            .interaction(&[Card::ActOfTreason, Card::DelverOfSecrets])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Flier),
                    Permanent::new(Card::DelverOfSecrets).transformed(),
                    Permanent::token(OCTOPUS_TOKEN),
                    Permanent::new(Card::Forest),
                ],
            )
            .hand(P0, &[Card::ActOfTreason, CRUSH])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                ME.targets(Prop::Flier),
                Resolve,
                ME.controls(Prop::Flier, 1),
                Action::Cast {
                    player: P0,
                    card: CRUSH,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                THEM.has(Zone::Hand, Prop::Flier, 1),
                THEM.has(Zone::Hand, Card::DelverOfSecrets, 1),
                THEM.controls(Card::Forest, 1),
                THEM.controls(OCTOPUS_TOKEN, 0),
                ME.controls(OCTOPUS_TOKEN, 1),
            ]),
        // The first spell of the turn: surge is not offered, only the {4}{U}{U} cast and
        // passing. Every nonland permanent returns to its owner's hand, and no Octopus comes.
        Scenario::new("cast first in the turn, it has no surge offer and makes no Octopus")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Prop::Flier])
            .hand(P0, &[CRUSH])
            .actions(&[
                ME.deciding(DecisionKind::Priority, 2),
                ME.casts(CRUSH),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.has(Zone::Hand, Prop::Flier, 1),
                ME.controls(Card::Island, 6),
                ME.controls(OCTOPUS_TOKEN, 0),
            ]),
        // After Lightning Bolt, surge is offered: {3}{U}{U} from five Islands, and the 8/8
        // Octopus is created after the permanents have left.
        Scenario::new("cast for its surge cost after Lightning Bolt, it makes an 8/8 Octopus")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::Flier])
            .hand(P0, &[Card::LightningBolt, CRUSH])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                Action::Cast {
                    player: P0,
                    card: CRUSH,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                THEM.has(Zone::Hand, Prop::Flier, 1),
                ME.token_pt(OCTOPUS_TOKEN, 8, 8),
                ME.controls(OCTOPUS_TOKEN, 1),
            ]),
        // After Lightning Bolt, cast for its mana cost instead: the surge cost was not paid,
        // so no Octopus.
        Scenario::new("cast for its mana cost after Lightning Bolt, it makes no Octopus")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::Flier])
            .hand(P0, &[Card::LightningBolt, CRUSH])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                Action::Cast {
                    player: P0,
                    card: CRUSH,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE,
                },
                Resolve,
                THEM.has(Zone::Hand, Prop::Flier, 1),
                ME.controls(OCTOPUS_TOKEN, 0),
            ]),
    ];
}
