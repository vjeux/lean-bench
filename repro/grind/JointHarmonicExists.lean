import Lib.DiscreteSeries.FlenstedJensen.FlenstedJensenInvariance
import Lib.DiscreteSeries.Theta.JointHarmonicUnique

/-! grind behaviour change, from `Lib/DiscreteSeries/Theta/JointHarmonicExists.lean`
(`IsMatch.isLayering`, the `grind [Units.ext, s.injective]` after the final `all_goals simp [...]`;
the last of its goals). The goal below was produced by `extract_goal` on Lean v4.36.0 +
Mathlib v4.36.0; the goal state before `grind` is the same on v4.35.0 + Mathlib v4.35.0
(checked with `trace_state`). v4.35.0: `grind` succeeds. v4.36.0: `grind` fails. -/

open Matrix MvPolynomial Finset Units Function Fischer

example : ∀ {R C : Type} [inst : Fintype R] [inst_1 : Fintype C]
  {ε : R → ℤˣ} {ε' : C → ℤˣ} {ι : Type} [inst_2 : Fintype ι] {T : FockDualPair ε ε' ι} {l : HCParam ε}
  {l' : HCParam ε'},
  IsMatch T l l' →
    ∀ (s : Equiv.Perm (ℤˣ × ℤˣ)) {w : ι → ℕ},
      w =
          (fun x ↦
              if l x.1 - 2 * T.γ + (↑(Fintype.card C) : ℤ) = -(↑(Fintype.card R) : ℤ) + (2 * T.γ' - l' x.2) then
                if
                    |(↑(Fintype.card R) : ℤ) - (↑(Fintype.card C) : ℤ)| <
                      (↑T.σ : ℤ) * (↑(ε x.1) : ℤ) * (↑(ε' x.2) : ℤ) *
                        (-(↑(Fintype.card R) : ℤ) + (2 * T.γ' - l' x.2)) then
                  (T.relWeight l x.1).natAbs
                else 0
              else 0) ∘
            (⇑T.varEquiv.symm : ι → R × C) →
        (∀ (i j : R), ε i = ε j → l j < l i → l.lowestKType j ≤ l.lowestKType i) →
          (∀ {r : R},
              T.relWeight l r ≠ 0 →
                ∃ c, T.IsMatchedPair l l' r c ∧ (↑(T.varSign (r, c)) : ℤ) = (T.relWeight l r).sign) →
            ∀ (a : Fin (univ.sup w)) (a_1 b : ℤˣ) (a_2 : R) (b_1 : C),
              ((↑a : ℕ) <
                  if l a_2 - 2 * T.γ + (↑(Fintype.card C) : ℤ) = -(↑(Fintype.card R) : ℤ) + (2 * T.γ' - l' b_1) then
                    if
                        |(↑(Fintype.card R) : ℤ) - (↑(Fintype.card C) : ℤ)| <
                          (↑T.σ : ℤ) * (↑(ε a_2) : ℤ) * (↑(ε' b_1) : ℤ) *
                            (-(↑(Fintype.card R) : ℤ) + (2 * T.γ' - l' b_1)) then
                      (T.relWeight l a_2).natAbs
                    else 0
                  else 0) →
                (s : ℤˣ × ℤˣ → ℤˣ × ℤˣ) (ε a_2, ε' b_1) = (a_1, b) →
                  ∀ (r : R),
                    ε r = ε a_2 →
                      0 < (↑T.σ : ℤ) * (↑(ε a_2) : ℤ) * (↑(ε' b_1) : ℤ) * (l r - l a_2) →
                        ∃ x,
                          ((↑a : ℕ) <
                              if
                                  l r - 2 * T.γ + (↑(Fintype.card C) : ℤ) =
                                    -(↑(Fintype.card R) : ℤ) + (2 * T.γ' - l' x) then
                                if
                                    |(↑(Fintype.card R) : ℤ) - (↑(Fintype.card C) : ℤ)| <
                                      (↑T.σ : ℤ) * (↑(ε r) : ℤ) * (↑(ε' x) : ℤ) *
                                        (-(↑(Fintype.card R) : ℤ) + (2 * T.γ' - l' x)) then
                                  (T.relWeight l r).natAbs
                                else 0
                              else 0) ∧
                            (s : ℤˣ × ℤˣ → ℤˣ × ℤˣ) (ε r, ε' x) = (a_1, b) := by
  intro R C _ _ ε ε' ι _ T l l' _ s w _ _ _
  grind [Units.ext, s.injective]
