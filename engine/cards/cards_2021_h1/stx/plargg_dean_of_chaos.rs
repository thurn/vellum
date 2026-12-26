// Generated from the card store by `just card header`: notes go below the end marker.
//! Plargg, Dean of Chaos {1}{R}
//! Legendary Creature — Orc Shaman, 2/2
//!
//! {T}, Discard a card: Draw a card.
//! {4}{R}, {T}: Reveal cards from the top of your library until you reveal a nonlegendary, nonland
//! card with mana value 3 or less. You may cast that card without paying its mana cost. Put all
//! revealed cards not cast this way on the bottom of your library in a random order.
//!
//! Augusta, Dean of Order {2}{W}
//! Legendary Creature — Human Cleric, 1/3
//!
//! Other tapped creatures you control get +1/+0.
//! Other untapped creatures you control get +0/+1.
//! Whenever you attack, untap each creature you control, then tap any number of creatures you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURES_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = card_with_shape(
    Card::PlarggDeanOfChaos,
    PrintedShape::PlarggDeanOfChaos,
    &[
        Printed::PlarggDeanOfChaos.abilities(&[
            Ability::activated(Cost::of_parts(&[
                CostPart::TAP,
                CostPart::discard(Filter::Any),
            ]))
            .effect(&draw(you(), 1)),
            Ability::activated(Cost::of(mana("{4}{R}"), &[CostPart::TAP])).effect(
                &Effect::RevealUntil {
                    player: Players::You,
                    filter: Filter::All(&[
                        Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                        Filter::Not(&Filter::Types(Types::LAND)),
                        mana_value_at_most(3),
                    ]),
                    then: Some(&Revealed::new(
                        PutTo::CastFreeOrBottom,
                        LibraryRest::Bottom(LibraryOrder::Random),
                    )),
                },
            ),
        ]),
        Printed::AugustaDeanOfOrder.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Tapped,
                ]))),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 0)],
            }),
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Not(&Filter::Tapped),
                ]))),
                condition: None,
                modifications: &[Modification::ModifyPt(0, 1)],
            }),
            Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
                Effect::Untap(permanents(CREATURES_YOU_CONTROL)),
                sequence(&[
                    choose_any_number(
                        you(),
                        permanents(CREATURES_YOU_CONTROL),
                        Prompt::new(Purpose::Choose),
                    ),
                    Effect::Tap(those()),
                ]),
            ])),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLARGG: &str = Card::PlarggDeanOfChaos;
    const BEARS: &str = Card::GrizzlyBears;
    const ELVES: &str = Card::LlanowarElves;
    const BASE: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[
                PLARGG,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        // A land and a card of mana value 5 lie above the card found.
        .library(P0, &[Card::Island, Card::SerraAngel, BEARS, Card::Forest]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Plargg: the card found is cast free")
            .actions(&[
                ME.activates(PLARGG, 1),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Library, Card::SerraAngel, 1),
                ME.has(Zone::Library, Card::Island, 1),
            ]),
        BASE.titled("Plargg: a card not cast goes to the bottom")
            .actions(&[
                ME.activates(PLARGG, 1),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.controls(BEARS, 0),
                ME.has(Zone::Library, BEARS, 1),
                ME.has(Zone::Hand, BEARS, 0),
            ]),
        Scenario::setup()
            .titled("Augusta: untaps every creature, then taps the chosen ones")
            .interaction(&[ELVES])
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[PLARGG])
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, BEARS, ELVES],
            )
            .actions(&[
                ME.casts_face(PLARGG, FaceIx::BACK),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                Resolve,
                ME.picks_up_to(ELVES),
                ME.done_picking(),
                ME.tapped(ELVES, 1),
                ME.tapped(BEARS, 0),
                ME.pt(ELVES, 2, 1),
                ME.pt(BEARS, 2, 3),
            ]),
    ];
}
