// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonny Pall, Clearcutter {3}{G}{U}{U}
//! Legendary Creature — Giant Scout, 6/5
//!
//! Reach
//! When Bonny Pall enters, create Beau, a legendary blue Ox creature token with "Beau's power and
//! toughness are each equal to the number of lands you control."
//! Whenever you attack, draw a card, then you may put a land card from your hand or graveyard onto
//! the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

static BEAU: CardDef = Token::Beau
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&YOUR_LANDS, &YOUR_LANDS)],
    })])
    .card();

/// "Draw a card, then you may put a land card from your hand or graveyard onto the battlefield."
static DRAW_THEN_PUT_LAND: Effect = sequence(&[
    draw(you(), 1),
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
        tapped: false,
        linked: false,
        attacking: None,
        attacking_if: None,
        counters_if: None,
        counters: &[],
        changed: &[],
    }),
]);

pub static CARD: CardDef = Printed::BonnyPallClearcutter
    .keywords(Keywords::REACH)
    .abilities(&[
        when_enters(&create_tokens(you(), &BEAU, 1)),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&DRAW_THEN_PUT_LAND),
    ])
    .card()
    .creating(&[&BEAU]);
