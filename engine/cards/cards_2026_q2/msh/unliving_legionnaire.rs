// Generated from the card store by `just card header`: notes go below the end marker.
//! Unliving Legionnaire {3}{B}
//! Creature — Vampire Villain, 3/2
//!
//! Flying
//! Power-up — {5}{B}{B}: Return up to one target creature card from your graveyard to your hand.
//! Put two +1/+1 counters on this creature. (Activate each power-up ability only once. Reduce the
//! cost by its mana cost if it entered this turn.)
// End of the generated card header.
// Provisional (unread 2fcea4d0953b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnlivingLegionnaire
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{B}{B}")))
        .power_up()
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            add_counters(this(), CounterKind::PlusOne, 2),
        ]))])
    .card();
