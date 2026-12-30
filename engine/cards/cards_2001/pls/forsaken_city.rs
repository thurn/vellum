// Generated from the card store by `just card header`: notes go below the end marker.
//! Forsaken City
//! Land
//!
//! This land doesn't untap during your untap step.
//! At the beginning of your upkeep, you may exile a card from your hand. If you do, untap this
//! land.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForsakenCity
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Hand, &Players::You, Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            if_then(Condition::Did, &Effect::Untap(this())),
        ])),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("exiling a card at upkeep untaps Forsaken City")
                .permanents(P0, &[Permanent::new(Card::ForsakenCity).tapped()])
                .hand(P0, &[Prop::Vanilla])
                .library(P0, &[Card::Swamp; 4])
                .library(P1, &[Card::Swamp; 4])
                .actions(&[
                    advance_to(3, TurnStep::Upkeep),
                    ME.tapped(Card::ForsakenCity, 1),
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Exile, Prop::Vanilla, 1),
                    ME.tapped(Card::ForsakenCity, 0),
                ]),
        ];
}
