//! What an ability reads of what a cost took other than the object itself: how many objects, the
//! total power of the creatures a spell's additional cost sacrificed, or what kind of object it was.
//!
//! Implements: none. Checks whether the engine supports the costs in a card definition.

use vellum_card::{
    Ability, AbilityKind, Amount, Chosen, Condition, CostAction, CostPart, Face, Measure, Node,
    Objects,
};

/// How many times `a` reads how many objects a cost took.
pub(super) fn counts_paid(a: &Ability) -> usize {
    let mut counts = 0;
    a.walk(&mut |node| {
        if let Node::Amount(Amount::Count(Objects::Paid(_))) = node {
            counts += 1;
        }
    });
    counts
}

/// Whether every reference of `a` to what a cost took asks what kind of object it was
/// ([`Condition::Is`]): "If the discarded card was a Zombie card".
pub(super) fn asks_only_what_kind(a: &Ability) -> bool {
    let (mut references, mut kinds) = (0usize, 0usize);
    a.walk(&mut |node| {
        references += usize::from(matches!(node, Node::Objects(Objects::Paid(_))));
        kinds += usize::from(matches!(
            node,
            Node::Condition(Condition::Is(Objects::Paid(_), _))
        ));
    });
    references == kinds
}

/// Whether `a` reads the total power of what a cost sacrificed ([`Amount::TotalPowerPaid`]), which
/// only a spell keeps ([`keeps`]).
pub(super) fn reads(a: &Ability) -> bool {
    let mut reads = false;
    a.walk(&mut |node| reads |= matches!(node, Node::Amount(Amount::TotalPowerPaid)));
    reads
}

/// Whether the engine keeps what the spell ability `a` of `face` reads of what a cost took, where
/// that is the total power of the creatures sacrificed ([`Amount::TotalPowerPaid`]): the one part
/// of the additional cost paid with objects sacrifices any number of permanents
/// ([`CostPart::sacrifice_any_number`]). The spell keeps the total as its X, so no cost it may be
/// cast for has an {X} or sets one.
pub(super) fn keeps(face: &Face, a: &Ability) -> bool {
    let mut with_objects = (face.additional_cost.iter())
        .filter(|part| matches!(part, CostPart::Chosen(..) | CostPart::Choose(_)));
    let sacrifices_any_number = matches!(
        (with_objects.next(), with_objects.next()),
        (
            Some(CostPart::Chosen(
                CostAction::Sacrifice,
                Chosen {
                    measure: Measure::AtLeast(_),
                    ..
                },
            )),
            None,
        )
    );
    let announces_x = face.cost.x > 0
        || face.casting.iter().any(|option| option.cost().x > 0)
        || (face.additional_cost.iter()).any(|part| matches!(part, CostPart::LifeX));
    let mut others = false;
    a.walk(&mut |node| {
        others |= matches!(
            node,
            Node::Objects(Objects::Paid(_)) | Node::Amount(Amount::X)
        );
    });
    a.kind() == AbilityKind::Spell && sacrifices_any_number && !announces_x && !others
}

#[cfg(test)]
mod tests {
    use vellum_card::{Ability, Amount, CardDef, Effect, Face, Players, SizedTokens};

    use super::super::{Unpayable, ability};

    static TOKEN: CardDef = vellum_card::definition::card("Token", &[Face::EMPTY]);
    static SIZED: SizedTokens = SizedTokens {
        player: Players::You,
        token: &TOKEN,
        count: Amount::Fixed(1),
        size: Amount::TotalPowerPaid,
    };
    static EFFECT: Effect = Effect::CreateSizedTokens(&SIZED);

    /// The size of a token is an operand of its own, which must be asked whether it reads what a
    /// cost took as any other amount is.
    #[test]
    fn a_token_sized_by_what_a_cost_took_needs_a_cost_that_keeps_it() {
        let made = Ability::spell().effect(&EFFECT);
        assert!(made.names_paid());
        assert_eq!(ability(&made), Err(Unpayable::Named));
    }
}
