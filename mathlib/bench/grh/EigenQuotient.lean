import Lib.PadicHodge.Comparison.CrystallineLimit

-- lean-bench: from grh-compact's src/Lib/Shimura/Eigenspace/EigenQuotient.lean
-- (https://github.com/lsernau/grh-lean; Copyright 2026 Anthropic, PBC; Apache License 2.0;
-- see NOTICE). Changed: these options, which grh-compact's lakefile.toml sets for every file,
-- are set here; the declarations `exists_isEigenQuotient`, `IsEigenQuotient.isCrystalline` and
-- `IsEigenQuotient.isKilledBy`, which the last lemma does not use, are removed.
set_option autoImplicit false
set_option relaxedAutoImplicit false
set_option maxSynthPendingDepth 3
set_option pp.unicode.fun true
set_option maxHeartbeats 4000000

/-! Part of: Galois representation cut out of cohomology by a Hecke eigensystem; Eichler-Shimura
(known result; see Lib.Cohomology.PointClass.GaloisRep).

This file: Largest Hecke eigen-quotient of cohomology: existence, continuity, crystallinity, killed
Frobenius, weights. -/

open Polynomial TensorProduct Submodule Module LinearMap IsScalarTower nonZeroDivisors
  ModuleCat.Algebra DFinsupp
variable {ℓ Γ ι σ} [ThePrime ℓ] [Group Γ] [Fintype ι] {V : ι → ModuleCat ℚ_[ℓ]}
  [∀ i, Module.Finite ℚ_[ℓ] (V i)] (ρ : ∀ i, Representation ℚ_[ℓ] Γ (V i)) (T : ∀ i, σ → End ℚ_[ℓ]
  (V i)) (θ : σ → PadicAlgCl ℓ) {N} (r : Γ →* GL (Fin N) (PadicAlgCl ℓ))
  (F : ∀ i, V i →ₗ[ℚ_[ℓ]] Fin N → PadicAlgCl ℓ)

/-- The ℚ_ℓ-linear maps F_i : V_i → ℚ̄_ℓ^N span, turn T_s into the scalar θ_s, intertwine ρ_i
with r, and are universal among maps to ℚ̄_ℓ-spaces turning T_s into θ_s. -/
def IsEigenQuotient := (∀ i g x, matrixRep r g (F i x) = F i (ρ i g x)) ∧
  span (PadicAlgCl ℓ) (.range fun x : Σ
  i, V i ↦ F _ x.2) = ⊤ ∧ (∀ i s x, F i (T i s x) = θ s • F i x) ∧ ∀ M [AddCommGroup.{0} M] [Module
  (PadicAlgCl ℓ) M] [Module ℚ_[ℓ] M] [IsScalarTower ℚ_[ℓ] (PadicAlgCl ℓ) M] (f : ∀ _, _ →ₗ[ℚ_[ℓ]]
  M), (∀ i s x, f i (T i s x) = θ s • f i x) → ∃ φ : _ →ₗ[PadicAlgCl ℓ] _, ∀ i x, φ (F i x) = f i x

variable {ρ T}

variable {θ r F} (h : IsEigenQuotient ρ T θ r F) {s : Finset ℕ} {m : ℕ → ℤ} {d : ℕ → ℕ} (t : ℕ →
  σ) [OverGp Γ ℓ] (hρ : ∀ i, IsCrystalline (ρ i))
include h hρ

/-- Let θ cut r out of crystalline ρ_i (toGp Γ open, the T_s commuting with each other and with Γ),
and η = γθ. If u is no jump of r at γ, some polynomial c with c(η) = 1 has c(T) killing the weight u
vectors (`HasHodgeTateWeight`) of each ℂ_ℓ ⊗ V_i. -/
lemma IsEigenQuotient.exists_word_kill_of_jump_eq_zero {γ : _ →ₐ[_] ℂ_[ℓ]} {u} {a : Gp ℓ} (ha : ∀ x,
  γ x = a x) (hc : ∀ i s g, Commute (T i s) (ρ i g)) (hc' : ∀ i s t, Commute (T i s) (T i t)) (e :
  jump (matrixRep r) γ u = 0) : ∃ c : List σ →₀ _, (c.sum fun L z ↦ z * (L.map (a ∘ θ)).prod) = 1 ∧
  ∀ i y, HasHodgeTateWeight (ρ i) u y
  → (c.sum fun L z ↦ z • ((L.map (T i)).prod.restrictScalars _).baseChange ℂ_[ℓ]) y = 0 := by
  let Φ v L : End _ (∀ i, hodgeTateMaps (ρ i) (toAlgHom ..) v) := piMap fun i ↦ hodgeTateMaps.pull
    (List.map (T i) L).prod (by simp_all [← End.mul_apply, (Commute.list_prod_left ..).eq])
  have := IsLocalization.isAlgebraic ℚ_[ℓ] ℤ_[ℓ]⁰
  refine (exists_words_comb_eq_zero (Φ u) (by aesop)
    (by intros; ext; exact congrArg _ congr($(hc' ..) _)) fun f
    hf ↦ let := γ.toModule; (@h.2.2.2 _ _ _ _ (of_algHom (γ.extendScalarsOfIsLocalization _ _⁰))
    (⟨f · |>.1.1, by simp [Algebra.smul_def]⟩) fun _ s _ ↦ by
    simpa [ha, RingHom.toModule_smul, Algebra.smul_def] using! congr(($(hf s) _).1 _)).elim fun φ
    hφ ↦ by ext; simp_all; exact hφ .. ▸ congr($(jump_eq_zero_iff.1 e ⟨_, φ.2⟩
              (mem_hodgeTateMaps_of_span h.2.1 (by simpa [↓h.1, ← hφ] using! (f _).2 ·.2))) _)).imp
    fun c ↦ .imp_right fun _ i y hy ↦ ?_
  have ⟨_, w, _, _, b, hb, _⟩ :=
    (hρ i).isPotCrys.exists_isHodgeTateFrame (finBasis ..) (toAlgHom ..)
  let Λ := liftBaseChange ℂ_[ℓ] (.restrictScalars ℤ_[ℓ] (S := ℚ_[ℓ])
    ⟨(b.constr ℕ b).flip.1, by simp⟩)
  refine (forall_dual_apply_eq_zero_iff ℂ_[ℓ] _).1 fun φ ↦ (show φ = Λ.flip ⟨(((liftBaseChangeEquiv
    _).symm φ).extendScalarsOfIsLocalization _⁰ ℚ_[ℓ]).1, by simp [Algebra.smul_def]⟩ by
    ext; simp [Λ]) ▸ congr($(b.ext (f₂ := 0) fun l ↦ ?_) _)
  let z := c.sum (fun L ↦ (· • Φ _ L)) (Pi.single i ⟨_, hb l⟩) i
  exact congr($(show Λ.flip _ ∘ₗ _ = Λ.flip z by ext; simp +zetaDelta [hodgeTateMaps.pull,
    Finsupp.sum]) y).trans (if e : w l = u then by aesop (erase simp finsupp_sum_apply) else
    have ⟨_, _, x, _⟩ := y.exists_sum_tmul_eq
    tate_eq_zero_of_chi_twist (e ∘ neg_inj.1) (nhds_one_le_map_nearOne Γ ((Filter.Eventually.all
      (z.2 <|
    x ·)).mono fun g _ ↦ by simpa [Λ, *, Finset.smul_sum, tensorAction] using congr(Λ $(hy g) z))))
