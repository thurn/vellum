// Generated from the card store by `just card header`: notes go below the end marker.
//! Call to Arms {1}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a color and an opponent.
//! White creatures get +1/+1 as long as the chosen color is the most common color among nontoken
//! permanents the chosen player controls but isn't tied for most common.
//! When the chosen color isn't the most common color among nontoken permanents the chosen player
//! controls or is tied for most common, sacrifice this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallToArms
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::WHITE),
                ]),
            },
            condition: Some(Condition::ChosenColorMostCommon),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::state(&Condition::Not(
            &Condition::ChosenColorMostCommon,
        )))
        .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CALL: &str = Card::CallToArms;

    pub const SCENARIOS: &[Scenario] = &[
        // Green is the color of both permanents, and white of one.
        Scenario::new("white creatures of each player get +1/+1 for the most common color")
            .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Flier])
            .battlefield(P1, &[Prop::GreenWhiteCreature, Prop::GreenCreature])
            .hand(P0, &[CALL])
            .actions(&[
                ME.casts(CALL),
                Resolve,
                ME.chooses_color(Colors::GREEN),
                stack(0),
                ME.pt(Prop::Flier, 4, 2),
                THEM.pt(Prop::GreenWhiteCreature, 4, 4),
                THEM.pt(Prop::GreenCreature, 2, 2),
            ]),
        Scenario::new("a color tied for most common sacrifices it")
            .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Flier])
            .battlefield(P1, &[Prop::Vanilla, Prop::FlashCreature])
            .hand(P0, &[CALL])
            .actions(&[
                ME.casts(CALL),
                Resolve,
                ME.chooses_color(Colors::BLUE),
                ME.pt(Prop::Flier, 3, 1),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, CALL, 1),
            ]),
        // The token needs a card of the setup that creates it.
        Scenario::new("tokens do not count toward the most common color")
            .interaction(&[Card::FeastOrFamine])
            .graveyard(P1, &[Card::FeastOrFamine])
            .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Flier])
            .battlefield(P1, &[Prop::Vanilla])
            .permanents(
                P1,
                &[
                    Permanent::token("Zombie Token"),
                    Permanent::token("Zombie Token"),
                ],
            )
            .hand(P0, &[CALL])
            .actions(&[
                ME.casts(CALL),
                Resolve,
                ME.chooses_color(Colors::BLUE),
                stack(0),
                ME.pt(Prop::Flier, 4, 2),
            ]),
        Scenario::new("only the permanents of the chosen one of two opponents count")
            .seats(3)
            .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Flier])
            .battlefield(P1, &[Prop::Vanilla, Prop::Vanilla])
            .battlefield(P2, &[Prop::FlashCreature])
            .hand(P0, &[CALL])
            .actions(&[
                ME.casts(CALL),
                Resolve,
                ME.chooses_color(Colors::BLACK),
                ME.chooses_player(Player(P2)),
                stack(0),
                ME.pt(Prop::Flier, 4, 2),
            ]),
    ];
}
