// Generated from the card store by `just card header`: notes go below the end marker.
//! Aladdin's Lamp {10}
//! Artifact
//!
//! {X}, {T}: The next time you would draw a card this turn, instead look at the top X cards of your
//! library, put all but one of them on the bottom of your library in a random order, then draw a
//! card. X can't be 0.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AladdinsLamp
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .x_not_zero()
            .effect(&replace_next_draw(
                you(),
                &sequence(&[
                    Effect::Dig {
                        player: you(),
                        library: None,
                        look: Amount::X,
                        take: Taken::None,
                        top: 1,
                        top_optional: false,
                        rest: LibraryRest::Bottom(LibraryOrder::Random),
                    },
                    draw(you(), 1),
                ]),
            ))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LAMP: &str = Card::AladdinsLamp;
    const DIVINATION: &str = Card::Divination;
    const ISLANDS: &[&str] = &[Card::Island; 9];

    pub const SCENARIOS: &[Scenario] = &[
        // The second card of Divination is drawn as usual: the effect replaces one draw.
        Scenario::new("the next draw takes the chosen one of the top three cards")
            .interaction(&[DIVINATION])
            .battlefield(P0, ISLANDS)
            .permanents(P0, &[Permanent::new(LAMP)])
            .hand(P0, &[DIVINATION])
            .library(
                P0,
                &[Card::Plains, Card::Swamp, Card::Mountain, Card::Forest],
            )
            .actions(&[
                ME.activates(LAMP, 0),
                ME.x(3),
                Resolve,
                ME.casts(DIVINATION),
                Resolve,
                ME.picks(Card::Swamp),
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has_cards(Zone::Library, 2),
            ]),
        // Ruling: "If you use more than one Lamp effect, the second one will end up replacing the
        // card being drawn with the first one."
        Scenario::new("a second Lamp replaces the draw of the first")
            .interaction(&[DIVINATION])
            .battlefield(P0, ISLANDS)
            .permanents(P0, &[Permanent::new(LAMP), Permanent::new(LAMP)])
            .hand(P0, &[DIVINATION])
            .library(
                P0,
                &[
                    Card::Plains,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.activates(LAMP, 0),
                ME.x(2),
                Resolve,
                ME.activates(LAMP, 0),
                ME.x(3),
                Resolve,
                ME.casts(DIVINATION),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(LAMP),
                ME.picks(Card::Swamp),
                ME.picks(Card::Mountain),
                ME.has(Zone::Hand, Card::Mountain, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has_cards(Zone::Library, 3),
            ]),
        Scenario::new("with fewer cards than X the player looks at all of them")
            .interaction(&[DIVINATION])
            .battlefield(P0, ISLANDS)
            .permanents(P0, &[Permanent::new(LAMP)])
            .hand(P0, &[DIVINATION])
            .library(P0, &[Card::Plains, Card::Swamp])
            .actions(&[
                ME.activates(LAMP, 0),
                ME.x(5),
                Resolve,
                ME.casts(DIVINATION),
                Resolve,
                ME.picks(Card::Swamp),
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        Scenario::new("with an empty library the draw still happens and the player loses")
            .interaction(&[DIVINATION])
            .battlefield(P0, ISLANDS)
            .permanents(P0, &[Permanent::new(LAMP)])
            .hand(P0, &[DIVINATION])
            .library(P0, &[])
            .actions(&[
                ME.activates(LAMP, 0),
                ME.x(1),
                Resolve,
                ME.casts(DIVINATION),
                Resolve,
                wins(THEM),
            ]),
        Scenario::new("an effect that replaced no draw ends with the turn")
            .battlefield(P0, ISLANDS)
            .permanents(P0, &[Permanent::new(LAMP)])
            .library(P0, &[Card::Plains, Card::Swamp, Card::Mountain])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.activates(LAMP, 0),
                ME.x(2),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.library_top(&[Card::Swamp, Card::Mountain]),
            ]),
    ];
}
