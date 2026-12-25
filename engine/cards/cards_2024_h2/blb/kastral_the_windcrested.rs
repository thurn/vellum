// Generated from the card store by `just card header`: notes go below the end marker.
//! Kastral, the Windcrested {3}{W}{U}
//! Legendary Creature — Bird Scout, 4/5
//!
//! Flying
//! Whenever one or more Birds you control deal combat damage to a player, choose one —
//! • You may put a Bird creature card from your hand or graveyard onto the battlefield with a
//! finality counter on it.
//! • Put a +1/+1 counter on each Bird you control.
//! • Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const BIRD_CREATURE: Filter = Filter::All(&[creature(), Filter::Subtype(Subtype::Bird)]);
const YOUR_BIRDS: Filter = Filter::All(&[Filter::Subtype(Subtype::Bird), yours()]);

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &sequence(&[
            may_choose(
                you(),
                Objects::And(
                    &cards_in(Zone::Hand, &Players::You, BIRD_CREATURE),
                    &cards_in(Zone::Graveyard, &Players::You, BIRD_CREATURE),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: Some(Players::You),
                tapped: false,
                linked: false,
                attacking: None,
                attacking_if: None,
                counters_if: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
            }),
        ]),
        &[],
    ),
    Mode::new(
        &add_counters(permanents(YOUR_BIRDS), CounterKind::PlusOne, 1),
        &[],
    ),
    Mode::new(&draw(you(), 1), &[]),
]);

pub static CARD: CardDef = Printed::KastralTheWindcrested
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::combat_damage_batch(
        YOUR_BIRDS,
        Players::EachPlayer,
    ))
    .choosing(&MODES)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KASTRAL: &str = Card::KastralTheWindcrested;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Kastral returns a Bird from the graveyard with a Bird in hand also offered",
    )
    .interaction(&[Card::BirdsOfParadise, Card::SuntailHawk])
    .battlefield(P0, &[KASTRAL])
    .hand(P0, &[Card::SuntailHawk])
    .graveyard(P0, &[Card::BirdsOfParadise])
    .actions(&[
        ME.attacks_with(KASTRAL),
        ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
        THEM.life(16),
        Resolve,
        ME.yes(),
        ME.deciding(DecisionKind::ChooseObject, 2),
        ME.picks(Card::BirdsOfParadise),
        ME.has(Zone::Battlefield, Card::BirdsOfParadise, 1),
        ME.counters(Card::BirdsOfParadise, CounterKind::Finality, 1),
        ME.has(Zone::Hand, Card::SuntailHawk, 1),
    ])];
}
