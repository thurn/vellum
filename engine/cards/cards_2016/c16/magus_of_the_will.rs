// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Will {2}{B}
//! Creature — Human Wizard, 3/3
//!
//! {2}{B}, {T}, Exile this creature: Until end of turn, you may play lands and cast spells from
//! your graveyard. If a card would be put into your graveyard from anywhere this turn, exile that
//! card instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Your graveyard" holds the cards you own; a token put there is not a card.
static YOUR_CARDS: Filter =
    Filter::All(&[Filter::Owned(&Players::You), Filter::Not(&Filter::Token)]);

pub static CARD: CardDef = Printed::MagusOfTheWill
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP, CostPart::EXILE])).effect(
            &sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::PlayLandsFrom(Zone::Graveyard),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::CastFromGraveyard {
                            spells: Filter::Any,
                            parts: &[],
                            enters_with: None,
                        },
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
                replace_until(
                    &Replacement::put_into(&YOUR_CARDS, Zone::Graveyard, Zone::Exile),
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGUS: &str = Card::MagusOfTheWill;
    const BOLT: &str = Card::LightningBolt;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Magus of the Will's cards are paid for, and go to exile from the stack and battlefield",
    )
    .interaction(&[BOLT])
    .battlefield(
        P0,
        &[
            MAGUS,
            BEARS,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Mountain,
        ],
    )
    .graveyard(P0, &[BOLT, Card::Forest])
    .actions(&[
        ME.activates(MAGUS, 0),
        ME.has(Zone::Exile, MAGUS, 1),
        Resolve,
        ME.casts(BOLT),
        ME.targets(BEARS),
        ME.tapped(Card::Mountain, 1),
        Resolve,
        ME.has(Zone::Exile, BOLT, 1),
        ME.has(Zone::Exile, BEARS, 1),
        ME.has(Zone::Graveyard, BOLT, 0),
        ME.plays(Card::Forest),
        ME.controls(Card::Forest, 1),
    ])];
}
