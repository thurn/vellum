// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinging Study {4}{B}
//! Instant
//!
//! You draw X cards and you lose X life, where X is the mana value of a commander you own on the
//! battlefield or in the command zone.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingingStudy
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        choose_for_mana_value(COMMANDERS_IN_PLAY_OR_COMMAND_ZONE),
        with_saved_count(
            &Amount::ManaValue(Objects::Those),
            &sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::Carried,
                },
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::Carried,
                },
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STUDY: &str = Card::StingingStudy;

    /// A Commander game in which player 0 can cast Stinging Study and draw five cards.
    const POD: Scenario = Scenario::setup()
        .format(GameFormat::Commander)
        .command_zone(P1, &[Prop::ColorlessCreature])
        .battlefield(P0, &[Card::Swamp; 5])
        .hand(P0, &[STUDY])
        .library(P0, &[Card::Island; 6]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("with commanders of mana value 2 and 3 their owner chooses which counts")
            .command_zone(P0, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.casts(STUDY),
                Resolve,
                ME.picks(Prop::Flier),
                ME.has_cards(Zone::Hand, 3),
                ME.life(37),
            ]),
        POD.titled("two commanders with the same mana value leave nothing to choose")
            .command_zone(P0, &[Prop::Vanilla, Prop::GreenCreature])
            .actions(&[
                ME.casts(STUDY),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.life(38),
            ]),
        POD.titled("a commander that an opponent controls still counts for its owner")
            .command_zone(P0, &[])
            .commander(P0, Prop::Flier)
            .at(2, P1, TurnStep::PrecombatMain)
            .interaction(&[Card::Threaten])
            .battlefield(
                P0,
                &[
                    Prop::Flier,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Card::Mountain; 3])
            .hand(P1, &[Card::Threaten])
            .actions(&[
                THEM.casts(Card::Threaten),
                Resolve,
                THEM.controls(Prop::Flier, 1),
                THEM.passes(),
                ME.casts(STUDY),
                ME.has_cards(Zone::Hand, 3),
                ME.life(37),
            ]),
        Scenario::new("a player with no commander draws nothing and loses no life")
            .battlefield(P0, &[Card::Swamp; 5])
            .hand(P0, &[STUDY])
            .actions(&[
                ME.casts(STUDY),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                ME.life(20),
            ]),
    ];
}
