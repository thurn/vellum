// Generated from the card store by `just card header`: notes go below the end marker.
//! Séance Board {2}
//! Artifact
//!
//! Morbid — At the beginning of each end step, if a creature died this turn, put a soul counter on
//! this artifact.
//! {T}: Add X mana of any one color, where X is the number of soul counters on this artifact. Spend
//! this mana only to cast instant, sorcery, Demon, and Spirit spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeanceBoard
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::Soul, 1)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Counters(
                Objects::This,
                CounterKind::Soul,
            ))],
        )
        .spent_only(&ManaRestriction {
            cast: Filter::AnyOf(&[
                instant_or_sorcery(),
                Filter::Subtype(Subtype::Demon),
                Filter::Subtype(Subtype::Spirit),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOARD: &str = Card::SeanceBoard;
    const FIVE_SOULS: &[Permanent] = &[Permanent::new(BOARD).counters(CounterKind::Soul, 5)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Séance Board's soul counters pay for a Demon spell")
            .interaction(&[Card::BloodgiftDemon])
            .permanents(P0, FIVE_SOULS)
            .hand(P0, &[Card::BloodgiftDemon])
            .actions(&[
                ME.casts(Card::BloodgiftDemon),
                Resolve,
                ME.controls(Card::BloodgiftDemon, 1),
                ME.tapped(BOARD, 1),
            ]),
        // The creature is no Demon or Spirit, so its mana comes from the Forests.
        Scenario::new("Séance Board does not pay for another creature spell")
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .permanents(P0, FIVE_SOULS)
            .hand(P0, &[Card::GrizzlyBears])
            .actions(&[
                ME.casts(Card::GrizzlyBears),
                ME.tapped(BOARD, 0),
                ME.tapped(Card::Forest, 2),
            ]),
    ];
}
