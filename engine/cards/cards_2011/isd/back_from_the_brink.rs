// Generated from the card store by `just card header`: notes go below the end marker.
//! Back from the Brink {4}{U}{U}
//! Enchantment
//!
//! Exile a creature card from your graveyard and pay its mana cost: Create a token that's a copy of
//! that card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BackFromTheBrink
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::CREATURE)),
        CostPart::PaidCardManaCost,
    ]))
    .as_a_sorcery()
    .effect(&create_copy(you(), Objects::Paid(CostAction::Exile)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRINK: &str = Card::BackFromTheBrink;
    const CORPSE: &str = Card::WalkingCorpse;
    const TITAN: &str = Card::GraveTitan;
    const BALLISTA: &str = Card::WalkingBallista;
    const KRRIK: &str = Card::KrrikSonOfYawgmoth;
    const TENDER: &str = Card::MoltTender;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Back from the Brink offers only the creature card that can be paid for")
            .interaction(&[TITAN])
            .battlefield(P0, &[BRINK, SWAMP, SWAMP, SWAMP])
            .graveyard(P0, &[TITAN, CORPSE])
            .actions(&[
                ME.activates(BRINK, 0),
                ME.has(Zone::Exile, CORPSE, 1),
                ME.has(Zone::Graveyard, TITAN, 1),
                ME.tapped(SWAMP, 2),
                Resolve,
                ME.token_pt(CORPSE, 2, 2),
            ]),
        Scenario::new("Back from the Brink pays the mana cost of the card that was picked")
            .interaction(&[TITAN])
            .battlefield(P0, &[BRINK, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
            .graveyard(P0, &[TITAN, CORPSE])
            .actions(&[
                ME.activates(BRINK, 0),
                ME.picks(TITAN),
                ME.has(Zone::Exile, TITAN, 1),
                ME.tapped(SWAMP, 6),
                Resolve,
                ME.token_pt(TITAN, 6, 6),
            ]),
        Scenario::new("Back from the Brink needs the colors of the card's mana cost")
            .interaction(&[BALLISTA])
            .battlefield(P0, &[BRINK, Card::Island, Card::Island, Card::Island])
            .graveyard(P0, &[CORPSE])
            .graveyard(P1, &[BALLISTA])
            .hand(P0, &[Card::Island])
            .actions(&[ME.can_activate(BRINK, false)]),
        // The {X} of an exiled card is 0, and so is that of the token.
        Scenario::new("Back from the Brink pays nothing for a card that costs {X}{X}")
            .interaction(&[BALLISTA])
            .battlefield(P0, &[BRINK, SWAMP, SWAMP])
            .graveyard(P0, &[BALLISTA])
            .actions(&[
                ME.activates(BRINK, 0),
                ME.has(Zone::Exile, BALLISTA, 1),
                ME.tapped(SWAMP, 0),
                Resolve,
                ME.controls(BALLISTA, 0),
            ]),
        Scenario::new("Back from the Brink pays Phyrexian mana with life")
            .interaction(&[KRRIK])
            .battlefield(P0, &[BRINK, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
            .graveyard(P0, &[KRRIK])
            .actions(&[
                ME.activates(BRINK, 0),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.life(16),
                ME.tapped(SWAMP, 5),
                Resolve,
                ME.controls(KRRIK, 1),
            ]),
        // The card is exiled for the cost, so it can't be exiled for the mana that pays it.
        Scenario::new("Back from the Brink pays with no mana that needs the card it exiles")
            .interaction(&[TENDER])
            .battlefield(P0, &[BRINK, TENDER, SWAMP])
            .graveyard(P0, &[CORPSE])
            .hand(P0, &[SWAMP])
            .actions(&[ME.can_activate(BRINK, false)]),
        Scenario::new("Back from the Brink offers no card that its own mana would take")
            .interaction(&[TENDER, BALLISTA])
            .battlefield(P0, &[BRINK, TENDER, TENDER])
            .graveyard(P0, &[CORPSE, BALLISTA])
            .actions(&[
                ME.activates(BRINK, 0),
                ME.has(Zone::Exile, BALLISTA, 1),
                ME.has(Zone::Graveyard, CORPSE, 1),
            ]),
        Scenario::new("Back from the Brink pays with mana that exiles another card")
            .interaction(&[TENDER])
            .battlefield(P0, &[BRINK, TENDER, SWAMP])
            .graveyard(P0, &[CORPSE, SWAMP])
            .actions(&[
                ME.activates(BRINK, 0),
                ME.chooses_color(Colors::BLACK),
                ME.has(Zone::Exile, CORPSE, 1),
                Resolve,
                ME.has(Zone::Exile, SWAMP, 1),
                ME.token_pt(CORPSE, 2, 2),
            ]),
    ];
}
