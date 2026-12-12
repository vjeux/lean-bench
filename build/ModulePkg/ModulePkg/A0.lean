module
public import ModulePkg.Base

public section

@[expose] public def aVal_0 (x : Nat) : Nat := baseTransform 0 x + 0
@[simp] theorem a_lemma_0_0 (x : Nat) : aVal_0 (x + 5) = baseTransform 0 (x + 5) + 0 := rfl
@[simp] theorem a_lemma_0_1 (x : Nat) : aVal_0 (x + 2) = baseTransform 0 (x + 2) + 0 := rfl
@[simp] theorem a_lemma_0_2 (x : Nat) : aVal_0 (x + 12) = baseTransform 0 (x + 12) + 0 := rfl
@[simp] theorem a_lemma_0_3 (x : Nat) : aVal_0 (x + 1) = baseTransform 0 (x + 1) + 0 := rfl
@[simp] theorem a_lemma_0_4 (x : Nat) : aVal_0 (x + 11) = baseTransform 0 (x + 11) + 0 := rfl
@[simp] theorem a_lemma_0_5 (x : Nat) : aVal_0 (x + 4) = baseTransform 0 (x + 4) + 0 := rfl
@[simp] theorem a_lemma_0_6 (x : Nat) : aVal_0 (x + 8) = baseTransform 0 (x + 8) + 0 := rfl
@[simp] theorem a_lemma_0_7 (x : Nat) : aVal_0 (x + 7) = baseTransform 0 (x + 7) + 0 := rfl
@[simp] theorem a_lemma_0_8 (x : Nat) : aVal_0 (x + 6) = baseTransform 0 (x + 6) + 0 := rfl
@[simp] theorem a_lemma_0_9 (x : Nat) : aVal_0 (x + 10) = baseTransform 0 (x + 10) + 0 := rfl
@[simp] theorem a_lemma_0_10 (x : Nat) : aVal_0 (x + 6) = baseTransform 0 (x + 6) + 0 := rfl
@[simp] theorem a_lemma_0_11 (x : Nat) : aVal_0 (x + 9) = baseTransform 0 (x + 9) + 0 := rfl
theorem a_bound_0 (x y : Nat) (h : x ≤ y) : aVal_0 x ≤ aVal_0 y := by
  simp only [aVal_0]
  have := baseTransform_mono 0 x y h; omega

end

private theorem a_priv_0_0 (a b c : Nat) (h1 : a + 1 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_0 a + 26 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_1 (a b c : Nat) (h1 : a + 10 ≤ b) (h2 : b + 6 ≤ c) :
    aVal_0 a + 32 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_2 (a b c : Nat) (h1 : a + 27 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_0 a + 90 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_3 (a b c : Nat) (h1 : a + 20 ≤ b) (h2 : b + 23 ≤ c) :
    aVal_0 a + 86 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_4 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_0 a + 22 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_5 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 25 ≤ c) :
    aVal_0 a + 82 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_6 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_0 a + 50 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_7 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_0 a + 48 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_8 (a b c : Nat) (h1 : a + 10 ≤ b) (h2 : b + 11 ≤ c) :
    aVal_0 a + 42 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_9 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_0 a + 54 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_10 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 23 ≤ c) :
    aVal_0 a + 92 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_11 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 29 ≤ c) :
    aVal_0 a + 102 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_12 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_0 a + 92 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_13 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 6 ≤ c) :
    aVal_0 a + 18 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_14 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_0 a + 78 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_15 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_0 a + 50 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_16 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 24 ≤ c) :
    aVal_0 a + 96 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_17 (a b c : Nat) (h1 : a + 29 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_0 a + 112 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_18 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_0 a + 68 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
private theorem a_priv_0_19 (a b c : Nat) (h1 : a + 20 ≤ b) (h2 : b + 17 ≤ c) :
    aVal_0 a + 74 ≤ aVal_0 c := by
  simp only [aVal_0, baseTransform]; omega
