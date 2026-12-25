// Generated from the card store by `just card header`: notes go below the end marker.
//! Borborygmos and Fblthp {2}{G}{U}{R}
//! Legendary Creature — Cyclops Homunculus, 6/5
//!
//! Whenever Borborygmos and Fblthp enters or attacks, draw a card, then you may discard any number
//! of land cards. When you discard one or more cards this way, Borborygmos and Fblthp deals twice
//! that much damage to target creature.
//! {1}{U}: Put Borborygmos and Fblthp into its owner's library third from the top.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS_IN_HAND: Objects = cards_in(Zone::Hand, &you(), land());

const DRAW_AND_DISCARD: Effect = sequence(&[
    draw(you(), 1),
    may_choose_hidden(
        you(),
        LANDS_IN_HAND,
        Prompt::new(Purpose::Discard).most(u16::MAX),
    ),
    discard_cards(those()),
    reflexive_carrying(if_you_do(), 3, &Amount::Times(2, &Amount::ThatMany)),
]);

pub static CARD: CardDef = Printed::BorborygmosAndFblthp
    .abilities(&[
        when_enters(&DRAW_AND_DISCARD),
        whenever_attacks(&DRAW_AND_DISCARD).in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{1}{U}")))
            .effect(&put_into_library(this(), LibraryPosition::FromTop(3))),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Carried,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BORBORYGMOS: &str = Card::BorborygmosAndFblthp;

    pub const SCENARIOS: &[Scenario] = &[
        // Three discarded lands make 6 damage, which kills the 6/5. Three damage would not.
        Scenario::new("Borborygmos and Fblthp deals twice the lands discarded")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Island,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[BORBORYGMOS, Card::Swamp, Card::Swamp])
            .library(P0, &[Card::Swamp, Card::Swamp])
            .actions(&[
                ME.casts(BORBORYGMOS),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::Swamp),
                ME.picks_up_to(Card::Swamp),
                ME.picks_up_to(Card::Swamp),
                ME.targets(BORBORYGMOS),
                Resolve,
                ME.has(Zone::Graveyard, BORBORYGMOS, 1),
                ME.has(Zone::Graveyard, Card::Swamp, 3),
            ]),
    ];
}
