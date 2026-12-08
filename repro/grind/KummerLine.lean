import Lib.PadicComparison.Descent.ReductionModP

/-! grind behaviour change, from `Lib/Cohomology/ProperBaseChange/KummerLine.lean` (`line_mayer_vietoris`,
the `grind` after `simp [φ, mul_pow, Prod.ext_iff, Subtype.ext_iff, smul_def'] at e o this ⊢`).
The goal below was produced by `extract_goal` on Lean v4.36.0 + Mathlib v4.36.0; the goal state
before `grind` is the same on v4.35.0 + Mathlib v4.35.0 (checked with `trace_state`).
v4.35.0: `grind` succeeds. v4.36.0: `grind` fails. -/

open PrimeSpectrum Polynomial CommRingCat Ideal.Quotient IsLocalization IsLocalRing IsAIC Submodule
  Algebra AlgebraMonoidAlgebra Pointwise IsScalarTower Subring Set Filter algebraMap

example {A B C D : Type} [inst : CommRing A] [inst_1 : CommRing B]
  [inst_2 : CommRing C] [inst_3 : CommRing D] [inst_4 : Algebra A B] [inst_5 : Algebra A C] [inst_6 : Algebra A D]
  [inst_7 : Algebra B D] [inst_8 : Algebra C D] [inst_9 : IsScalarTower A B D] (I : Ideal A)
  [inst_10 : IsScalarTower A C D] (t : B) (s : C) [inst_11 : Away t D] [inst_12 : Away s D]
  (hts : (↑t : D) * (↑s : D) = 1) (hD : ∀ (x : D), IsIntegral (↥A[(↑t : D), (↑s : D)]) x) [inst_13 : IsDomain A]
  [inst_14 : IsDomain D] {ℓ : ℕ} [inst_15 : ThePrime ℓ] (u_1 : IsUnit (↑ℓ : A)) [inst_16 : IsAIC A] [inst_17 : IsAIC B]
  [inst_18 : IsAIC C]
  (hA : ∀ (x : B) (y : C), (↑x : D) = (↑y : D) → (x, y) ∈ range (⇑(algebraMap A (B × C)) : A → B × C))
  (i_1 :
    (∃ a,
        (algebraMap A B : A → B) a * (1 - t) = 1 ∧
          ((algebraMap A C : A → C) a - 1) * (s - 1) = 1 ∧
            Away a B ∧ (a * (a - 1) ∈ I ∨ ∀ r ∈ I, ∃ ε, ε + r * ε ^ 2 = 1)) ∨
      IsAICLocal A)
  (hI : ∀ {E : Type} [inst_19 : CommRing E] (ψ : A →+* E), ∀ x ∈ Ideal.map ψ I, ∃ i ∈ I, (ψ : A → E) i ∣ x) :
  let f := IsScalarTower.toAlgHom A B D;
  let g := IsScalarTower.toAlgHom A C D;
  (∀ {E : Type} [inst_19 : CommRing E] {ψ : A →+* E} {i : A},
      i ∈ I → (Ideal.Quotient.mk (Ideal.map ψ I) : E → E ⧸ Ideal.map ψ I) ((ψ : A → E) i) = 0) →
    ∀ (x : B) (y : C),
      IsIdempotentElem ((Ideal.Quotient.mk (Ideal.map (algebraMap A B) I) : B → B ⧸ Ideal.map (algebraMap A B) I) x) →
        IsIdempotentElem ((Ideal.Quotient.mk (Ideal.map (algebraMap A C) I) : C → C ⧸ Ideal.map (algebraMap A C) I) y) →
          ∀ {h₁ : Ideal.map (algebraMap A B) I ≤ Ideal.comap (algebraMap B D) (Ideal.map (algebraMap A D) I)},
            let r := Ideal.quotientMap (Ideal.map (algebraMap A D) I) (algebraMap B D) h₁;
            ∀ {h₂ : Ideal.map (algebraMap A C) I ≤ Ideal.comap (algebraMap C D) (Ideal.map (algebraMap A D) I)},
              let q := Ideal.quotientMap (Ideal.map (algebraMap A D) I) (algebraMap C D) h₂;
              IsIdempotentElem
                  ((q : C ⧸ Ideal.map (algebraMap A C) I → D ⧸ Ideal.map (algebraMap A D) I)
                    ((Ideal.Quotient.mk (Ideal.map (algebraMap A C) I) : C → C ⧸ Ideal.map (algebraMap A C) I) y)) →
                PrimeSpectrum.comap r ⁻¹'
                      (↑(basicOpen
                            ((Ideal.Quotient.mk (Ideal.map (algebraMap A B) I) : B → B ⧸ Ideal.map (algebraMap A B) I)
                              x)) :
                        Set (PrimeSpectrum (B ⧸ Ideal.map (algebraMap A B) I))) =
                    PrimeSpectrum.comap q ⁻¹'
                      (↑(basicOpen
                            ((Ideal.Quotient.mk (Ideal.map (algebraMap A C) I) : C → C ⧸ Ideal.map (algebraMap A C) I)
                              y)) :
                        Set (PrimeSpectrum (C ⧸ Ideal.map (algebraMap A C) I))) →
                  (r : B ⧸ Ideal.map (algebraMap A B) I → D ⧸ Ideal.map (algebraMap A D) I)
                        ((Ideal.Quotient.mk (Ideal.map (algebraMap A B) I) : B → B ⧸ Ideal.map (algebraMap A B) I) x) =
                      (q : C ⧸ Ideal.map (algebraMap A C) I → D ⧸ Ideal.map (algebraMap A D) I)
                        ((Ideal.Quotient.mk (Ideal.map (algebraMap A C) I) : C → C ⧸ Ideal.map (algebraMap A C) I) y) →
                    ∀ ϖ ∈ I,
                      ∀ (α β : D),
                        ((f : B → D) x, (g : C → D) y) * (1 - ((g : C → D) y, (f : B → D) x)) =
                            ((↑(ofId A D) : A →+* D).prod (↑(ofId A D) : A →+* D) : A → D × D) ϖ * (α, β) →
                          ∀ (S : Subring A) (F : Submodule (↥S) D),
                            {1, (f : B → D) x, (g : C → D) y, α, β} ⊆ (↑F : Set D) →
                              IsNoetherian (↥S) (SubmoduleElem F) →
                                (∀ (n : ℕ),
                                    ∃ P ≤ (IsScalarTower.toAlgHom (↥S) B D).toLinearMap.range,
                                      ∃ Q ≤ (IsScalarTower.toAlgHom (↥S) C D).toLinearMap.range,
                                        ∃ M ∈ Icc (F ^ n) (P ⊔ Q ⊔ F), M.FG ∧ P * Q ≤ M) →
                                  let φ := f.toLinearMap.coprod (-g.toLinearMap);
                                  let N := Submodule.restrictScalars (↥S) φ.range;
                                  ∀ (E : Subalgebra (↥S) D),
                                    F ≤ (Subalgebra.toSubmodule : Subalgebra (↥S) D → Submodule (↥S) D) E →
                                      (Subalgebra.toSubmodule : Subalgebra (↥S) D → Submodule (↥S) D) E ≤ N ⊔ F →
                                        ∀ (k : ℕ),
                                          ¬Submodule.comap (ϖ ^ (k + 1) • F.subtype) N >
                                                Submodule.comap (ϖ ^ k • F.subtype) N →
                                            (f : B → D) x ∈ E →
                                              (g : C → D) y ∈ E →
                                                α ∈ E →
                                                  β ∈ E →
                                                    let n := k.succ;
                                                    ∀ (j l : ↥E) (w : B × C) (z : ↥F),
                                                      (f : B → D) w.1 + -(g : C → D) w.2 + (↑z : D) =
                                                          (↑j : D) * α ^ n - (↑l : D) * β ^ n →
                                                        (1 - (1 - (f : B → D) x ^ n) ^ n) *
                                                                (1 - (g : C → D) y ^ n) ^ n =
                                                              (f : B → D) x ^ n * (1 - (g : C → D) y) ^ n * (↑j : D) ∧
                                                            (1 - (1 - (g : C → D) y ^ n) ^ n) *
                                                                (1 - (f : B → D) x ^ n) ^ n =
                                                              (g : C → D) y ^ n * (1 - (f : B → D) x) ^ n * (↑l : D) →
                                                          (f : B → D) x ^ n * (1 - (g : C → D) y) ^ n =
                                                                (algebraMap A D : A → D) ϖ ^ n * α ^ n ∧
                                                              (g : C → D) y ^ n * (1 - (f : B → D) x) ^ n =
                                                                (algebraMap A D : A → D) ϖ ^ n * β ^ n →
                                                            1 - (1 - (f : B → D) x ^ n) ^ n -
                                                                  (algebraMap A D : A → D) ϖ ^ n * (f : B → D) w.1 +
                                                                ((algebraMap A D : A → D) ϖ ^ n * (g : C → D) w.2 -
                                                                  (1 - (1 - (g : C → D) y ^ n) ^ n)) =
                                                              (algebraMap A D : A → D) ϖ ^ n * (↑z : D) := by
  grind
