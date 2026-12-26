package org.mage.test.vellum;

import java.util.Arrays;
import java.util.List;
import java.util.Objects;
import java.util.function.BiPredicate;
import java.util.function.Function;

/**
 * Pairs the permanents a snapshot expects with the permanents XMage has, when several of one
 * player's permanents share a name. XMage puts the different tokens of one effect onto the
 * battlefield in the order of a hash map, so a token's position among those of its name says
 * nothing about which token it is.
 */
final class SnapshotMatcher {
    private SnapshotMatcher() {}

    /**
     * The index in `actual` of each of `expected`, pairing every one of both lists exactly once,
     * or null when no such pairing exists. A pair must satisfy `fits`. `hosts[i]` is the index in
     * `expected` of the permanent that `expected[i]` is attached to, or -1 where `fits` checks its
     * attachment itself. `id` and `attachedTo` give an actual permanent's identity and its host's.
     */
    static <E, A> int[] match(List<E> expected, List<A> actual, BiPredicate<E, A> fits,
            int[] hosts, Function<A, Object> id, Function<A, Object> attachedTo) {
        int count = expected.size();
        if (actual.size() != count) {
            return null;
        }
        Search search = new Search(count, hosts);
        for (int a = 0; a < count; a++) {
            search.ids[a] = id.apply(actual.get(a));
            search.attachedTo[a] = attachedTo.apply(actual.get(a));
            for (int e = 0; e < count; e++) {
                search.fits[a][e] = fits.test(expected.get(e), actual.get(a));
            }
        }
        return search.place(0) ? search.chosen : null;
    }

    private static final class Search {
        final int[] hosts;
        final Object[] ids;
        final Object[] attachedTo;
        /** Whether each actual permanent (first index) fits each expected one. */
        final boolean[][] fits;
        final int[] chosen;
        final boolean[] used;

        Search(int count, int[] hosts) {
            this.hosts = hosts;
            ids = new Object[count];
            attachedTo = new Object[count];
            fits = new boolean[count][count];
            chosen = new int[count];
            used = new boolean[count];
        }

        /** Pairs the expected permanents from `e` on, and returns whether it could. */
        boolean place(int e) {
            if (e == chosen.length) {
                return true;
            }
            for (int a = 0; a < used.length; a++) {
                if (used[a] || !fits[a][e] || !attachmentsAgree(e, a) || repeats(e, a)) {
                    continue;
                }
                used[a] = true;
                chosen[e] = a;
                if (place(e + 1)) {
                    return true;
                }
                used[a] = false;
            }
            return false;
        }

        /** Whether pairing `e` with `a` agrees with the hosts and attachments paired before. */
        private boolean attachmentsAgree(int e, int a) {
            if (hosts[e] >= 0 && hosts[e] < e && !ids[chosen[hosts[e]]].equals(attachedTo[a])) {
                return false;
            }
            for (int earlier = 0; earlier < e; earlier++) {
                if (hosts[earlier] == e && !ids[a].equals(attachedTo[chosen[earlier]])) {
                    return false;
                }
            }
            return true;
        }

        /**
         * Whether an unused permanent before `a`, which `e` already failed with, is
         * interchangeable with it. Without this, a crowd of identical tokens beside one wrong
         * permanent would be tried in every order.
         */
        private boolean repeats(int e, int a) {
            for (int before = 0; before < a; before++) {
                if (!used[before] && Arrays.equals(fits[before], fits[a])
                        && Objects.equals(attachedTo[before], attachedTo[a])
                        && !isHost(before) && !isHost(a)) {
                    return true;
                }
            }
            return false;
        }

        private boolean isHost(int a) {
            return Arrays.asList(attachedTo).contains(ids[a]);
        }
    }
}
