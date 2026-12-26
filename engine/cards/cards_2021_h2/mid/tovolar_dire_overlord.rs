// Generated from the card store by `just card header`: notes go below the end marker.
//! Tovolar, Dire Overlord {1}{R}{G}
//! Legendary Creature — Human Werewolf, 3/3
//!
//! Whenever a Wolf or Werewolf you control deals combat damage to a player, draw a card.
//! At the beginning of your upkeep, if you control three or more Wolves and/or Werewolves, it
//! becomes night. Then transform any number of Human Werewolves you control.
//! Daybound
//!
//! Tovolar, the Midnight Scourge
//! Legendary Creature — Werewolf, 4/4
//!
//! Whenever a Wolf or Werewolf you control deals combat damage to a player, draw a card.
//! {X}{R}{G}: Target Wolf or Werewolf you control gets +X/+0 and gains trample until end of turn.
//! Nightbound
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const WOLF_OR_WEREWOLF: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Wolf),
    Filter::Subtype(Subtype::Werewolf),
]);

const PACK_HITS: Trigger = Trigger::deals_damage(
    Subject::A(Filter::All(&[WOLF_OR_WEREWOLF, yours()])),
    Dealing::Combat,
    DealtTo::Player,
);

const PACK: Objects = permanents(Filter::All(&[WOLF_OR_WEREWOLF, yours()]));

const HUMAN_WEREWOLVES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Werewolf),
    Filter::Subtype(Subtype::Human),
    yours(),
]));

pub static CARD: CardDef = card_with_shape(
    Card::TovolarDireOverlord,
    PrintedShape::TovolarDireOverlord,
    &[
        Printed::TovolarDireOverlord.abilities(&[
            Ability::triggered(&PACK_HITS).effect(&draw(you(), 1)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Count(&PACK),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ))
                .effect(&sequence(&[
                    Effect::ItBecomes(TimeOfDay::Night),
                    choose_any_number(you(), HUMAN_WEREWOLVES, Prompt::new(Purpose::Choose)),
                    transform(those()),
                ])),
            Ability::daybound(),
        ]),
        Printed::TovolarTheMidnightScourge.abilities(&[
            Ability::triggered(&PACK_HITS).effect(&draw(you(), 1)),
            Ability::activated(Cost::mana(mana("{X}{R}{G}")))
                .target(&TargetSpec::permanent(Filter::All(&[
                    WOLF_OR_WEREWOLF,
                    yours(),
                ])))
                .effect(&modify(
                    target(),
                    &[
                        Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0)),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                )),
            Ability::nightbound(),
        ]),
    ],
);
