// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron of the Orochi {6}{G}{G}
//! Legendary Creature — Spirit, 7/7
//!
//! Snake offering (You may cast this spell any time you could cast an instant by sacrificing a
//! Snake and paying the difference in mana costs between this and the sacrificed Snake. Mana cost
//! includes color.)
//! {T}: Untap all Forests and all green creatures. Activate only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatronOfTheOrochi
    .casting(&[CastingOption::offering(&[CostPart::sacrifice(
        Filter::Subtype(Subtype::Snake),
    )])])
    .abilities(&[Ability::activated(Cost::TAP)
        .once_each_turn()
        .effect(&Effect::Untap(permanents(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Forest),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ]),
        ]))))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Patron of the Orochi is cast from the command zone by offering a Snake")
                .interaction(&[Card::CoiledTinviper])
                .at(1, P0, TurnStep::PrecombatMain)
                .format(GameFormat::Commander)
                .battlefield(
                    P0,
                    &[
                        Card::CoiledTinviper,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .command_zone(P0, &[Card::PatronOfTheOrochi])
                .command_zone(P1, &[Prop::Vanilla])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: Card::PatronOfTheOrochi,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 40,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 40,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::PatronOfTheOrochi,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::CoiledTinviper),
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Forest,
                        count: 5,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Forest,
                        count: 0,
                    }),
                ]),
        ];
}
