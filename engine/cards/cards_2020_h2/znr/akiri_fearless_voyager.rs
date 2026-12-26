// Generated from the card store by `just card header`: notes go below the end marker.
//! Akiri, Fearless Voyager {1}{R}{W}
//! Legendary Creature — Kor Warrior, 3/3
//!
//! Whenever you attack a player with one or more equipped creatures, draw a card.
//! {W}: You may unattach an Equipment from a creature you control. If you do, tap that creature and
//! it gains indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Akiri attacks and unattaches nothing until the ability resolves. The creature is chosen
/// first, so that the Equipment can be unattached before that creature is tapped.
const UNATTACH_AND_TAP: Effect = sequence(&[
    choose(
        you(),
        permanents(Filter::All(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::AttachedTo(&Objects::Each),
        ])),
        Prompt::new(Purpose::Choose).most(1),
    ),
    Effect::Unattach(those()),
    Effect::Tap(Objects::Each),
    modify(
        Objects::Each,
        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = Printed::AkiriFearlessVoyager
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Equipped]),
            Declared::ANY.at_player(),
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&sequence(&[
            may_choose(
                you(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Equipped,
                ])),
                Prompt::new(Purpose::Choose).most(1),
            ),
            for_each_object(those(), &UNATTACH_AND_TAP),
        ])),
    ])
    .card();
