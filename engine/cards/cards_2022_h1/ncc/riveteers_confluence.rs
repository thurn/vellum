// Generated from the card store by `just card header`: notes go below the end marker.
//! Riveteers Confluence {2}{B}{R}{G}
//! Sorcery
//!
//! Choose three. You may choose the same mode more than once.
//! • You draw a card and you lose 1 life.
//! • Riveteers Confluence deals 1 damage to each creature and planeswalker you don't control.
//! • You may put a land card from your hand or graveyard onto the battlefield tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_YOURS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    Filter::Not(&yours()),
]));

static PUT_LAND: Effect = sequence(&[
    may_choose(
        you(),
        Objects::And(
            &cards_in(Zone::Hand, &Players::You, land()),
            &cards_in(Zone::Graveyard, &Players::You, land()),
        ),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    put_onto_battlefield(&PutOnto {
        objects: those(),
        under: Some(Players::You),
        tapped: true,
        linked: false,
        attacking: None,
        attacking_if: None,
        counters_if: None,
        counters: &[],
        changed: &[],
    }),
]);

pub static CARD: CardDef = Printed::RiveteersConfluence
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(3),
            &[
                Mode::new(&sequence(&[draw(you(), 1), lose_life(you(), 1)]), &[]),
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(NOT_YOURS),
                        amount: Amount::Fixed(1),
                    },
                    &[],
                ),
                Mode::new(&PUT_LAND, &[]),
            ],
        )
        .repeating(),
    )])
    .card();
