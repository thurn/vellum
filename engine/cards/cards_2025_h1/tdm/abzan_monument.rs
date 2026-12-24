// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Monument {2}
//! Artifact
//!
//! When this artifact enters, search your library for a basic Plains, Swamp, or Forest card, reveal
//! it, put it into your hand, then shuffle.
//! {1}{W}{B}{G}, {T}, Sacrifice this artifact: Create an X/X white Spirit creature token, where X
//! is the greatest toughness among creatures you control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritTokenWXX
    .abilities(&[Ability::sized_by_x()])
    .card();

const CREATURES_YOU_CONTROL: Objects = permanents(Filter::All(&[creature(), yours()]));

static SIZED_SPIRIT: SizedTokens = SizedTokens {
    player: Players::You,
    token: &SPIRIT,
    count: Amount::Fixed(1),
    size: Amount::Greatest(Stat::Toughness, &CREATURES_YOU_CONTROL),
};

pub static CARD: CardDef = Printed::AbzanMonument
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Subtype(Subtype::Forest),
                ]),
            ]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::of(
            mana("{1}{W}{B}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .effect(&Effect::CreateSizedTokens(&SIZED_SPIRIT)),
    ])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
