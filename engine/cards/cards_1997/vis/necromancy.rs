// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromancy {2}{B}
//! Enchantment
//!
//! You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have
//! been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next
//! cleanup step.
//! When this enchantment enters, if it's on the battlefield, it becomes an Aura with "enchant
//! creature put onto the battlefield with Necromancy." Put target creature card from a graveyard
//! onto the battlefield under your control and attach this enchantment to it. When this enchantment
//! leaves the battlefield, that creature's controller sacrifices it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Necromancy is on the battlefield as an ordinary enchantment until its first ability resolves,
/// so an ability whose only target has become illegal leaves it there as one ([CR 608.2b]): "If
/// all its targets, for every instance of the word “target,” are now illegal, the spell or
/// ability doesn't resolve."
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
pub static CARD: CardDef = Printed::Necromancy
    .casting(&[CastingOption::FlashUntilCleanup])
    .abilities(&[
        when_enters(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::Aura),
                    Modification::grant(0),
                ],
                Duration::Indefinite,
            ),
            put_onto_battlefield(&PutOnto {
                linked: true,
                ..onto_battlefield_under(target(), you())
            }),
            attach(this(), those()),
            delay_with(1, Objects::PutOntoBattlefieldWithThis),
        ]))
        .only_if(&Condition::OnBattlefield(Objects::This))
        .target(&TargetSpec::graveyard_card(creature())),
        Ability::triggered(&Trigger::LEAVES.next()).effect(&sacrifice(carried_object())),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature().put_with_this())])
    .card();
