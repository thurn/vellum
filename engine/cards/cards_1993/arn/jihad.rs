// Generated from the card store by `just card header`: notes go below the end marker.
//! Jihad {W}{W}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a color and an opponent.
//! White creatures get +2/+1 as long as the chosen player controls a nontoken permanent of the
//! chosen color.
//! When the chosen player controls no nontoken permanents of the chosen color, sacrifice this
//! enchantment.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Nontoken permanents of the chosen color" the chosen player controls. The chosen player is
/// whose permanents these are, not part of the filter, which reads one chosen value.
const THEIRS: Objects = permanents_controlled_by(
    &Players::Chosen,
    Filter::All(&[
        Filter::Chosen(ChosenKind::Color),
        Filter::Not(&Filter::Token),
    ]),
);

pub static CARD: CardDef = Printed::Jihad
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
            condition: Some(Condition::Compare(
                Amount::Count(&THEIRS),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&THEIRS),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JIHAD: &str = Card::Jihad;
    const BLACK_TOKEN: &str = "Zombie Token";
    const THIRD: Player = Player(P2);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Jihad pumps every player's white creatures")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::GreenWhiteCreature,
                ],
            )
            .battlefield(P1, &[Prop::FlashCreature, Prop::Flier])
            .hand(P0, &[JIHAD])
            .actions(&[
                ME.casts(JIHAD),
                Resolve,
                ME.chooses_color(Colors::BLACK),
                stack(0),
                ME.pt(Prop::GreenWhiteCreature, 5, 4),
                THEM.pt(Prop::Flier, 5, 2),
                THEM.pt(Prop::FlashCreature, 3, 2),
            ]),
        // The token needs a card of the setup that creates it.
        Scenario::new("a token or another color does not keep Jihad")
            .interaction(&[Card::FeastOrFamine])
            .graveyard(P1, &[Card::FeastOrFamine])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::GreenWhiteCreature,
                ],
            )
            .permanents(P1, &[Permanent::token(BLACK_TOKEN)])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[JIHAD])
            .actions(&[
                ME.casts(JIHAD),
                Resolve,
                ME.chooses_color(Colors::BLACK),
                ME.pt(Prop::GreenWhiteCreature, 3, 3),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, JIHAD, 1),
            ]),
        Scenario::new("Jihad tracks only the chosen opponent of two")
            .seats(3)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::GreenWhiteCreature,
                ],
            )
            .battlefield(P1, &[Prop::FlashCreature])
            .hand(P0, &[JIHAD])
            .actions(&[
                ME.casts(JIHAD),
                Resolve,
                ME.chooses_color(Colors::BLACK),
                ME.chooses_player(THIRD),
                ME.pt(Prop::GreenWhiteCreature, 3, 3),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, JIHAD, 1),
            ]),
        Scenario::new("Jihad is sacrificed though the color returns under its trigger")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::GreenWhiteCreature,
                ],
            )
            .battlefield(
                P1,
                &[Card::Swamp, Card::Swamp, Card::Swamp, Prop::FlashCreature],
            )
            .hand(P0, &[JIHAD, Prop::Removal])
            .hand(P1, &[Prop::FlashCreature])
            .actions(&[
                ME.casts(JIHAD),
                Resolve,
                ME.chooses_color(Colors::BLACK),
                ME.pt(Prop::GreenWhiteCreature, 5, 4),
                ME.casts(Prop::Removal),
                Resolve,
                stack(1),
                ME.pt(Prop::GreenWhiteCreature, 3, 3),
                ME.passes(),
                // With every land tapped nobody can respond, so the creature spell resolves
                // by itself, above the trigger.
                THEM.casts(Prop::FlashCreature),
                stack(1),
                THEM.controls(Prop::FlashCreature, 1),
                ME.controls(JIHAD, 1),
                ME.pt(Prop::GreenWhiteCreature, 5, 4),
                Resolve,
                ME.has(Zone::Graveyard, JIHAD, 1),
                ME.pt(Prop::GreenWhiteCreature, 3, 3),
            ]),
    ];
}
