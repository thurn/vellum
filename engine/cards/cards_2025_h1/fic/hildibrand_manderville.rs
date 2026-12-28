// Generated from the card store by `just card header`: notes go below the end marker.
//! Hildibrand Manderville {1}{W}
//! Legendary Creature — Human Detective, 2/2
//!
//! Creature tokens you control get +1/+1.
//! When Hildibrand Manderville dies, you may cast it from your graveyard as an Adventure until the
//! end of your next turn.
//!
//! Gentleman's Rise {2}{B}
//! Instant — Adventure
//!
//! Create a 2/2 black Zombie creature token. (Then exile this card. You may cast the creature later
//! from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::HildibrandManderville,
    PrintedShape::HildibrandManderville,
    &[
        Printed::HildibrandManderville.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[creature(), Filter::Token, yours()])),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::triggered(&Trigger::DIES).effect(&permit_cast(
                you(),
                // "Your graveyard" is its owner's, so whoever controlled a card that they don't own
                // may not cast it.
                Objects::Matching(
                    &Objects::TriggeredOnIn(Zone::Graveyard),
                    Filter::Owned(&Players::You),
                ),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.as_an_adventure(),
            )),
        ]),
        Printed::GentlemansRise.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &ZOMBIE,
            1,
        ))]),
    ],
)
.creating(&[&ZOMBIE]);
