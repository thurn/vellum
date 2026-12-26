// Generated from the card store by `just card header`: notes go below the end marker.
//! Shigeki, Jukai Visionary {1}{G}
//! Legendary Enchantment Creature — Snake Druid, 1/3
//!
//! {1}{G}, {T}, Return Shigeki to its owner's hand: Reveal the top four cards of your library. You
//! may put a land card from among them onto the battlefield tapped. Put the rest into your
//! graveyard.
//! Channel — {X}{X}{G}{G}, Discard this card: Return X target nonlegendary cards from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShigekiJukaiVisionary
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::TAP, CostPart::RETURN_THIS],
        ))
        .effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(4),
            take: Taken::ChooseRevealed(&Choose {
                count: 1,
                up_to: true,
                filter: Filter::Types(Types::LAND),
                to: PutTo::Battlefield { tapped: true },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
        Ability::channel(mana("{X}{X}{G}{G}"))
            .target(&TargetSpec::exactly_x(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
