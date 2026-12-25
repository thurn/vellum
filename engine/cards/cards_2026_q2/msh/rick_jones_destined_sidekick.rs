// Generated from the card store by `just card header`: notes go below the end marker.
//! Rick Jones, Destined Sidekick {G}
//! Legendary Creature — Human Advisor, 0/3
//!
//! {3}, {T}: Mill four cards. You may put a Hero or enchantment card from among those cards into
//! your hand. (To mill four cards, put the top four cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (unread 4535cd88c8a0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RickJonesDestinedSidekick
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&sequence(&[
            mill(you(), 4),
            may_choose(
                you(),
                Objects::Matching(
                    &those(),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Hero),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
