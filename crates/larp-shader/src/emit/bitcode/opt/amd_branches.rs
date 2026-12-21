//! Radeon driver branch workaround: a conditional branch on a plain negation
//! (`br i1 (xor i1 c, true)`) is rewritten to the inner condition with its
//! destinations swapped, once per negation. AMD's RDNA compiler
//! (`amdxc64.dll`) can miscompile that pattern across the shadow classifier
//! and terrain tessellation chunk-eval compute permutations (black terrain,
//! stretched ground).
//!
//! Adapted from iceboerg00/larp-amd 5414ec2, LeagueRaINi's larp-amd #1026 (via
//! VGLALALA/vodka-rdna 6b35050, 1d86ea3) and silverspell03's #3969, by way of
//! VODKA v0.8.1 `emit/bitcode/opt/amd_branches.rs`; the plain-branch pass
//! only (VODKA's `Skinning` record-search fold for one program is not ported).

#[cfg(test)]
use super::{Bin, V};
use super::{Module, Term};

impl Module {
    /// Swaps the destinations of every conditional branch whose condition is
    /// a plain negation (`xor i1 c, true`), once per negation; the rest of
    /// the condition graph is left as it was (edges and phi predecessors stay
    /// valid because only the branch's destination labels change). True when
    /// any branch changed. Unreachable blocks can contain cyclic definitions,
    /// so a branch walks at most 64 negations. A branch whose two targets are
    /// the same is left as it is.
    pub(super) fn branch_on_plain_conditions(&mut self) -> bool {
        let mut changed = false;
        for b in 0..self.blocks.len() {
            let Some(Term::CondBr(mut c, mut t, mut f)) = self.blocks[b].term else {
                continue;
            };
            if t == f {
                continue;
            }
            for _ in 0..64 {
                let Some(inner) = self.bool_not(c) else { break };
                c = inner;
                std::mem::swap(&mut t, &mut f);
                changed = true;
            }
            self.blocks[b].term = Some(Term::CondBr(c, t, f));
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emit::bitcode::Op;

    #[test]
    fn plain_branch_walk_stops_after_64_negations() {
        let mut m = Module::default();
        let [entry, then, other] = [(); 3].map(|_| m.new_block());
        let cond = m.bool(true);
        let yes = m.bool(true);
        let first = m.bin(entry, Bin::Xor, cond, yes);
        let chain = (0..64).fold(first, |v, _| m.bin(entry, Bin::Xor, v, yes));
        m.terminate(entry, Term::CondBr(chain, then, other));
        m.terminate(then, Term::Ret);
        m.terminate(other, Term::Ret);
        // 64 negations come off in one walk; 64 swaps leave the targets as they were.
        assert!(m.branch_on_plain_conditions());
        assert!(matches!(
            m.term(entry),
            Some(Term::CondBr(v, a, b)) if (v, a, b) == (first, then, other)
        ));
        // The 65th negation: one swap.
        assert!(m.branch_on_plain_conditions());
        assert!(matches!(
            m.term(entry),
            Some(Term::CondBr(v, a, b)) if (v, a, b) == (cond, other, then)
        ));
        assert!(!m.branch_on_plain_conditions());
    }

    #[test]
    fn classifier_exchanges_targets_and_preserves_the_loop_phi() {
        let mut m = Module::default();
        let [entry, head, end] = [(); 3].map(|_| m.new_block());
        let i1 = m.int(1);
        let cond = m.phi(head, i1);
        let yes = m.bool(true);
        m.terminate(entry, Term::Br(head));
        let not = m.bin(head, Bin::Xor, yes, cond);
        m.set_phi(cond, vec![(yes, entry), (not, head)]);
        m.terminate(head, Term::CondBr(not, head, end));
        m.terminate(end, Term::Ret);
        assert!(m.branch_on_plain_conditions());
        assert!(matches!(
            m.term(head),
            Some(Term::CondBr(c, t, f)) if (c, t, f) == (cond, end, head)
        ));
        assert!(!m.branch_on_plain_conditions());
        let V::Inst(p) = cond else { unreachable!() };
        assert!(matches!(
            &m.insts[p as usize].op,
            Op::Phi(inc) if inc.as_slice() == [(yes, entry), (not, head)]
        ));
    }

    #[test]
    fn one_way_and_double_negation_branches() {
        let mut m = Module::default();
        let [entry, a, b] = [(); 3].map(|_| m.new_block());
        let cond = m.bool(true);
        let yes = m.bool(true);
        // `CondBr(c, a, a)` is left alone (no targets to swap).
        m.terminate(entry, Term::CondBr(cond, a, a));
        // `not (not c)` comes off in one walk: the inner condition, targets unchanged.
        let once = m.bin(a, Bin::Xor, cond, yes);
        let twice = m.bin(a, Bin::Xor, once, yes);
        m.terminate(a, Term::CondBr(twice, a, b));
        m.terminate(b, Term::Ret);
        assert!(m.branch_on_plain_conditions());
        assert!(matches!(
            m.term(entry),
            Some(Term::CondBr(v, x, y)) if (v, x, y) == (cond, a, a)
        ));
        assert!(matches!(
            m.term(a),
            Some(Term::CondBr(v, x, y)) if (v, x, y) == (cond, a, b)
        ));
    }

    #[test]
    fn optimise_rewrites_negated_branches_only_when_plain_branches_are_on() {
        use super::super::{DEAD, FOLD};
        let build = || {
            let mut m = Module::default();
            let i1 = m.int(1);
            let [entry, head, end] = [(); 3].map(|_| m.new_block());
            let cond = m.phi(head, i1);
            let yes = m.bool(true);
            let no = m.bool(false);
            m.terminate(entry, Term::Br(head));
            let not = m.bin(head, Bin::Xor, cond, yes);
            m.set_phi(cond, vec![(yes, entry), (no, head)]);
            m.terminate(head, Term::CondBr(not, end, head));
            m.terminate(end, Term::Ret);
            (m, head, end, cond, not)
        };
        // On: the branch tests `cond` with its targets swapped (back edge while
        // `cond` holds), and the xor nothing reads any more is dropped by dead-code
        // removal.
        let (mut on, head, end, cond, not) = build();
        on.optimise_with(FOLD | DEAD, true);
        assert!(matches!(
            on.term(head),
            Some(Term::CondBr(c, t, f)) if c == cond && t == head && f == end
        ));
        let V::Inst(id) = not else { unreachable!() };
        assert!(
            !on.blocks
                .iter()
                .any(|b| b.body.contains(&id) || b.phis.contains(&id)),
            "the unused xor is dropped"
        );
        // Off: untouched.
        let (mut off, head, end, _, not) = build();
        off.optimise_with(FOLD | DEAD, false);
        assert!(matches!(
            off.term(head),
            Some(Term::CondBr(c, t, f)) if c == not && t == end && f == head
        ));
    }
}
