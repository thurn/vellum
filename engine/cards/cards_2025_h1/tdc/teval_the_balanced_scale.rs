// Generated from the card store by `just card header`: notes go below the end marker.
//! Teval, the Balanced Scale {1}{B}{G}{U}
//! Legendary Creature — Spirit Dragon, 4/4
//!
//! Flying
//! Whenever Teval attacks, mill three cards. Then you may return a land card from your graveyard to
//! the battlefield tapped.
//! Whenever one or more cards leave your graveyard, create a 2/2 black Zombie Druid creature token.
// End of the generated card header.
// Provisional (unread a37ad7c53515, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Teval, the Balanced Scale
use vellum_card::PutOnto;
static ZOMBIE_DRUID: CardDef = Token::ZombieDruidToken.card();

pub static CARD: CardDef = Printed::TevalTheBalancedScale
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&sequence(&[
            mill(you(), 3),
            sequence(&[
                may_choose(
                    you(),
                    cards_in(Zone::Graveyard, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    tapped: true,
                    ..onto_battlefield(those())
                }),
            ]),
        ])),
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&create_tokens(you(), &ZOMBIE_DRUID, 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card()
    .creating(&[&ZOMBIE_DRUID]);
