// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana, the Last Hope {1}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 3
//!
//! +1: Up to one target creature gets -2/-1 until your next turn.
//! −2: Mill two cards, then you may return a creature card from your graveyard to your hand.
//! −7: You get an emblem with "At the beginning of your end step, create X 2/2 black Zombie
//! creature tokens, where X is two plus the number of Zombies you control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Liliana, the Last Hope
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static EMBLEM: CardDef = card(
    "Liliana, the Last Hope Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &ZOMBIE,
                Amount::Plus(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Zombie),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                Arrival::NONE,
            )),
    ])],
)
.creating(&[&ZOMBIE]);

pub static CARD: CardDef = Printed::LilianaTheLastHope
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, -1)],
                Duration::UntilYourNextTurn,
            )),
        Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
            mill(you(), 2),
            sequence(&[
                may_choose(
                    you(),
                    cards_in(Zone::Graveyard, &you(), creature()),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
        ])),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card()
    .creating(&[&EMBLEM]);
