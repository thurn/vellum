// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani Goldmane {2}{W}{W}
//! Legendary Planeswalker — Ajani, loyalty 4
//!
//! +1: You gain 2 life.
//! −1: Put a +1/+1 counter on each creature you control. Those creatures gain vigilance until end
//! of turn.
//! −6: Create a white Avatar creature token. It has "This token's power and toughness are each
//! equal to your life total."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Ajani Goldmane
static AVATAR: CardDef = Token::AvatarToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Life(Players::You),
            &Amount::Life(Players::You),
        )],
    })])
    .card();

pub static CARD: CardDef = Printed::AjaniGoldmane
    .abilities(&[
        Ability::loyalty(1).effect(&gain_life(you(), 2)),
        Ability::loyalty(-1).effect(&sequence(&[
            add_counters(permanents(creature_you_control()), CounterKind::PlusOne, 1),
            modify(
                permanents(creature_you_control()),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::loyalty(-6).effect(&create_tokens(you(), &AVATAR, 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&AVATAR]);
