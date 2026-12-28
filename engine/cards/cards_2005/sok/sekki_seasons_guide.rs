// Generated from the card store by `just card header`: notes go below the end marker.
//! Sekki, Seasons' Guide {5}{G}{G}{G}
//! Legendary Creature — Spirit, 0/0
//!
//! Sekki enters with eight +1/+1 counters on it.
//! If damage would be dealt to Sekki, prevent that damage, remove that many +1/+1 counters from
//! Sekki, and create that many 1/1 colorless Spirit creature tokens.
//! Sacrifice eight Spirits: Return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritToken.card();

pub static CARD: CardDef = Printed::SekkiSeasonsGuide
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(8),
        )),
        Ability::replacing(&Replacement::prevents_damage_for_removal_and_tokens(
            CounterKind::PlusOne,
            &SPIRIT,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Spirit),
            8,
        )]))
        .in_graveyard()
        .effect(&return_to_battlefield(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&SPIRIT]);
