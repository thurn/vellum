// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncle's Musings {2}{G}{G}
//! Sorcery
//!
//! Converge — Return up to X permanent cards from your graveyard to your hand, where X is the
//! number of colors of mana spent to cast this spell.
//! Exile Uncle's Musings.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnclesMusings
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        Effect::ChooseCards {
            player: you(),
            among: cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            ),
            count: Amount::Paid(PaidAmount::ColorsSpent),
            limit: PickLimit::UpTo,
            prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
        },
        return_to_hand(those()),
        exile(this()),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MUSINGS: &str = Card::UnclesMusings;
    const ELK: &str = Prop::Vanilla;
    const BEARS: &str = Prop::GreenCreature;
    const SHOCK: &str = Card::Shock;
    /// Two permanent cards and one that is not.
    const BURIED: &[&str] = &[ELK, BEARS, SHOCK];

    /// `ME` has Uncle's Musings, `lands` to pay for it and `buried` in the graveyard.
    const fn musing(
        name: &'static str,
        lands: &'static [&'static str],
        buried: &'static [&'static str],
    ) -> Scenario {
        Scenario::new(name)
            .interaction(&[SHOCK])
            .battlefield(P0, lands)
            .hand(P0, &[MUSINGS])
            .graveyard(P0, buried)
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Four green mana are one color.
        musing(
            "Uncle's Musings paid with one color returns one permanent card",
            &[Card::Forest; 4],
            BURIED,
        )
        .actions(&[
            ME.casts(MUSINGS),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Graveyard, ELK, 1),
            ME.has(Zone::Graveyard, SHOCK, 1),
            ME.has(Zone::Exile, MUSINGS, 1),
        ]),
        // Two green and two blue mana are two colors.
        musing(
            "Uncle's Musings paid with two colors returns two permanent cards",
            &[Card::Forest, Card::Forest, Card::Island, Card::Island],
            &[ELK, BEARS, Card::Plains, SHOCK],
        )
        .actions(&[
            ME.casts(MUSINGS),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(Card::Plains),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Hand, Card::Plains, 1),
            ME.has(Zone::Graveyard, ELK, 1),
            ME.has(Zone::Graveyard, SHOCK, 1),
            ME.has(Zone::Exile, MUSINGS, 1),
        ]),
        musing(
            "Uncle's Musings may return fewer cards than the colors spent",
            &[Card::Forest, Card::Forest, Card::Island, Card::Swamp],
            BURIED,
        )
        .actions(&[
            ME.casts(MUSINGS),
            Resolve,
            ME.picks_up_to(ELK),
            ME.done_picking(),
            ME.has(Zone::Hand, ELK, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Exile, MUSINGS, 1),
        ]),
        // It has no targets, so it resolves, and is exiled, with nothing to return.
        musing(
            "Uncle's Musings is exiled with no permanent card to return",
            &[Card::Forest; 4],
            &[SHOCK],
        )
        .actions(&[
            ME.casts(MUSINGS),
            Resolve,
            ME.has(Zone::Graveyard, SHOCK, 1),
            ME.has(Zone::Exile, MUSINGS, 1),
        ]),
    ];
}
