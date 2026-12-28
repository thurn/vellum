// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomb of Urami
//! Legendary Land
//!
//! {T}: Add {B}. Tomb of Urami deals 1 damage to you if you don't control an Ogre.
//! {2}{B}{B}, {T}, Sacrifice all lands you control: Create Urami, a legendary 5/5 black Demon
//! Spirit creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static URAMI: CardDef = Token::Urami.keywords(Keywords::FLYING).card();

const LANDS: Filter = Filter::Types(Types::LAND);

/// "If you don't control an Ogre".
const NO_OGRE: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Ogre),
        yours(),
    ]))),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::TombOfUrami
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Black)),
                if_then(NO_OGRE, &deal_damage_to(you(), 1)),
            ]),
        ),
        Ability::activated(Cost::of(
            mana("{2}{B}{B}"),
            &[CostPart::TAP, CostPart::sacrifice_all(LANDS)],
        ))
        .effect(&create_tokens(you(), &URAMI, 1)),
    ])
    .card()
    .creating(&[&URAMI]);
