module
public import ModulePkg.Base

public section

@[expose] public def aVal_16 (x : Nat) : Nat := baseTransform 16 x + 16
@[simp] theorem a_lemma_16_0 (x : Nat) : aVal_16 (x + 3) = baseTransform 16 (x + 3) + 16 := rfl
@[simp] theorem a_lemma_16_1 (x : Nat) : aVal_16 (x + 1) = baseTransform 16 (x + 1) + 16 := rfl
@[simp] theorem a_lemma_16_2 (x : Nat) : aVal_16 (x + 8) = baseTransform 16 (x + 8) + 16 := rfl
@[simp] theorem a_lemma_16_3 (x : Nat) : aVal_16 (x + 4) = baseTransform 16 (x + 4) + 16 := rfl
@[simp] theorem a_lemma_16_4 (x : Nat) : aVal_16 (x + 3) = baseTransform 16 (x + 3) + 16 := rfl
@[simp] theorem a_lemma_16_5 (x : Nat) : aVal_16 (x + 12) = baseTransform 16 (x + 12) + 16 := rfl
@[simp] theorem a_lemma_16_6 (x : Nat) : aVal_16 (x + 5) = baseTransform 16 (x + 5) + 16 := rfl
@[simp] theorem a_lemma_16_7 (x : Nat) : aVal_16 (x + 12) = baseTransform 16 (x + 12) + 16 := rfl
@[simp] theorem a_lemma_16_8 (x : Nat) : aVal_16 (x + 7) = baseTransform 16 (x + 7) + 16 := rfl
@[simp] theorem a_lemma_16_9 (x : Nat) : aVal_16 (x + 1) = baseTransform 16 (x + 1) + 16 := rfl
@[simp] theorem a_lemma_16_10 (x : Nat) : aVal_16 (x + 11) = baseTransform 16 (x + 11) + 16 := rfl
@[simp] theorem a_lemma_16_11 (x : Nat) : aVal_16 (x + 8) = baseTransform 16 (x + 8) + 16 := rfl
theorem a_bound_16 (x y : Nat) (h : x ≤ y) : aVal_16 x ≤ aVal_16 y := by
  simp only [aVal_16]
  have := baseTransform_mono 16 x y h; omega

end

private theorem a_priv_16_0 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_16 a + 50 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_1 (a b c : Nat) (h1 : a + 20 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_16 a + 94 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_2 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_16 a + 104 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_3 (a b c : Nat) (h1 : a + 28 ≤ b) (h2 : b + 11 ≤ c) :
    aVal_16 a + 78 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_4 (a b c : Nat) (h1 : a + 29 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_16 a + 64 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_5 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_16 a + 34 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_6 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_16 a + 62 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_7 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_16 a + 68 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_8 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_16 a + 46 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_9 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_16 a + 98 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_10 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_16 a + 68 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_11 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 14 ≤ c) :
    aVal_16 a + 42 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_12 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_16 a + 50 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_13 (a b c : Nat) (h1 : a + 28 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_16 a + 60 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_14 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_16 a + 88 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_15 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_16 a + 60 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_16 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_16 a + 102 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_17 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_16 a + 72 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_18 (a b c : Nat) (h1 : a + 1 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_16 a + 20 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
private theorem a_priv_16_19 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_16 a + 20 ≤ aVal_16 c := by
  simp only [aVal_16, baseTransform]; omega
