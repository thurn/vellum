// Generated from the card store by `just card header`: notes go below the end marker.
//! Vren, the Relentless {2}{U}{B}
//! Legendary Creature — Rat Rogue, 3/4
//!
//! Ward {2}
//! If a creature an opponent controls would die, exile it instead.
//! At the beginning of each end step, create X 1/1 black Rat creature tokens with "This token gets
//! +1/+1 for each other Rat you control," where X is the number of creatures that were exiled under
//! your opponents' control this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vren, the Relentless
static OTHER_RATS: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Rat),
    yours(),
]))));

static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::ModifyPtBy {
            power: &OTHER_RATS,
            toughness: &OTHER_RATS,
            signs: PtSigns::Plus,
        }],
    })])
    .card();

static THEIR_DYING: Filter = Filter::All(&[
    creature(),
    Filter::Whose(&Players::EachOpponent),
    Filter::InZone(Zone::Battlefield),
]);

pub static CARD: CardDef = Printed::VrenTheRelentless
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::replacing(&Replacement::put_into(
            &THEIR_DYING,
            Zone::Graveyard,
            Zone::Exile,
        )),
        Ability::triggered(&const { Trigger::step(TurnStep::End, Players::EachPlayer) }).effect(
            &create_tokens_arriving(
                you(),
                &RAT,
                Amount::Tally(
                    Players::EachOpponent,
                    Tally::CreaturesExiled,
                    Span::ThisTurn,
                ),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&RAT]);
