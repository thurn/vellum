// Generated from the card store by `just card header`: notes go below the end marker.
//! Spelunking {2}{G}
//! Enchantment
//!
//! When this enchantment enters, draw a card, then you may put a land card from your hand onto the
//! battlefield. If you put a Cave onto the battlefield this way, you gain 4 life.
//! Lands you control enter untapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRAW_THEN_LAND: Effect = sequence(&[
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
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }),
    if_then(
        Condition::Is(those(), Filter::Subtype(Subtype::Cave)),
        &gain_life(you(), 4),
    ),
]);

pub static CARD: CardDef = Printed::Spelunking
    .abilities(&[
        when_enters(&DRAW_THEN_LAND),
        Ability::replacing(&Replacement::enter_untapped(&Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
    ])
    .card();
