// Generated from the card store by `just card header`: notes go below the end marker.
//! Capricious Hellraiser {3}{R}{R}{R}
//! Creature — Phyrexian Dragon, 4/4
//!
//! This spell costs {3} less to cast if you have nine or more cards in your graveyard.
//! Flying
//! When this creature enters, exile three cards at random from your graveyard. Choose a
//! noncreature, nonland card from among them and copy it. You may cast the copy without paying its
//! mana cost.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapriciousHellraiser
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(3),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(9),
        )),
        // Three sequential random exiles sample uniformly without replacement from the graveyard;
        // there is no multi-card random-exile effect yet, so each exile emits its own event.
        when_enters(&sequence(&[
            choose_at_random(cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
            exile(those()),
            choose_at_random(cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
            exile(those()),
            choose_at_random(cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
            exile(those()),
            choose_cards_among(
                you(),
                Objects::Matching(
                    &Objects::ExiledThisWay,
                    Filter::All(&[noncreature(), nonland()]),
                ),
                1,
            ),
            may_cast_copy_free(Players::You, those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Capricious Hellraiser exiles three cards and casts a copy without paying",
    )
    .hand(P0, &[Card::CapriciousHellraiser])
    .battlefield(P0, &[Card::Mountain; 6])
    .graveyard(P0, &[Prop::Sorcery; 3])
    .battlefield(P1, &[Prop::Vanilla])
    .actions(&[
        ME.casts(Card::CapriciousHellraiser),
        Resolve,
        Resolve,
        ME.chooses(DecisionKind::CastOffer, Prop::Sorcery),
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.controls(Card::CapriciousHellraiser, 1),
        THEM.controls(Prop::Vanilla, 0),
        ME.has_cards(Zone::Graveyard, 0),
        ME.has_cards(Zone::Exile, 3),
    ])];
}
