// Generated from the card store by `just card header`: notes go below the end marker.
//! Zimone and Dina {B}{G}{U}
//! Legendary Creature — Human Dryad, 3/4
//!
//! Whenever you draw your second card each turn, target opponent loses 2 life and you gain 2 life.
//! {T}, Sacrifice another creature: Draw a card. You may put a land card from your hand onto the
//! battlefield tapped. If you control eight or more lands, repeat this process once.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Draw a card. You may put a land card from your hand onto the battlefield tapped."
const PROCESS: Effect = sequence(&[
    draw(you(), 1),
    may_choose_hidden(
        you(),
        cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    put_onto_battlefield(&PutOnto {
        objects: those(),
        under: None,
        tapped: true,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }),
]);

const EIGHT_LANDS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[land(), yours()]))),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::ZimoneAndDina
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 2),
                gain_life(you(), 2),
            ])),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ]))
        .effect(&sequence(&[PROCESS, if_then(EIGHT_LANDS, &PROCESS)])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
