// Generated from the card store by `just card header`: notes go below the end marker.
//! Cemetery Prowler {1}{G}{G}
//! Creature — Wolf, 3/4
//!
//! Vigilance
//! Whenever this creature enters or attacks, exile a card from a graveyard.
//! Spells you cast cost {1} less to cast for each card type they share with cards exiled with this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Exile a card from a graveyard."
static EXILE_A_CARD: Effect = sequence(&[
    choose(
        you(),
        Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        },
        Prompt::new(Purpose::Choose).most(1),
    ),
    exile_linked(those()),
]);

pub static CARD: CardDef = Printed::CemeteryProwler
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&EXILE_A_CARD),
        whenever_attacks(&EXILE_A_CARD).in_paragraph_before(),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessPerSharedCardType(&Objects::ExiledWithThis),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The Forests pay for Cemetery Prowler, so {1}{U}{U} is paid only as {U}{U}.
        Scenario::new("Cemetery Prowler makes spells of the exiled card's type cost {1} less")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::CemeteryProwler, Prop::Removal])
            .graveyard(P0, &[Prop::Instant])
            .actions(&[
                ME.casts(Card::CemeteryProwler),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, Prop::Instant, 1),
                ME.casts(Prop::Removal),
                Resolve,
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
    ];
}
