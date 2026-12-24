// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Innistrad {2}{B}{B}
//! Battle — Siege, defense 5
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! Flash
//! When this Siege enters, target creature an opponent controls gets -13/-13 until end of turn.
//!
//! Deluge of the Dead
//! Enchantment
//!
//! When this enchantment enters, create two 2/2 black Zombie creature tokens.
//! {2}{B}: Exile target card from a graveyard. If it was a creature card, create a 2/2 black Zombie
//! creature token.
// End of the generated card header.
// Provisional (unread 0ff193a933d5, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Invasion of Innistrad // Deluge of the Dead
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfInnistrad,
    PrintedShape::InvasionOfInnistrad,
    &[
        Printed::InvasionOfInnistrad
            .keywords(Keywords::FLASH)
            .abilities(&[
                Ability::siege(),
                Ability::triggered(&Trigger::ENTERS)
                    .target(&TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                        ]),
                    ))
                    .effect(&modify(
                        target(),
                        &[Modification::ModifyPt(-13, -13)],
                        Duration::EndOfTurn,
                    )),
            ]),
        Printed::DelugeOfTheDead.abilities(&[
            when_enters(&create_tokens(you(), &ZOMBIE, 2)),
            Ability::activated(Cost::mana(mana("{2}{B}")))
                .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
                .effect(&sequence(&[
                    exile(target()),
                    if_then(
                        Condition::Is(those(), Filter::Types(Types::CREATURE)),
                        &create_tokens(you(), &ZOMBIE, 1),
                    ),
                ])),
        ]),
    ],
)
.creating(&[&ZOMBIE]);
