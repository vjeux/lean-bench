module
public import ModulePkg.Base

public section

@[expose] public def aVal_15 (x : Nat) : Nat := baseTransform 15 x + 15
@[simp] theorem a_lemma_15_0 (x : Nat) : aVal_15 (x + 9) = baseTransform 15 (x + 9) + 15 := rfl
@[simp] theorem a_lemma_15_1 (x : Nat) : aVal_15 (x + 9) = baseTransform 15 (x + 9) + 15 := rfl
@[simp] theorem a_lemma_15_2 (x : Nat) : aVal_15 (x + 1) = baseTransform 15 (x + 1) + 15 := rfl
@[simp] theorem a_lemma_15_3 (x : Nat) : aVal_15 (x + 5) = baseTransform 15 (x + 5) + 15 := rfl
@[simp] theorem a_lemma_15_4 (x : Nat) : aVal_15 (x + 3) = baseTransform 15 (x + 3) + 15 := rfl
@[simp] theorem a_lemma_15_5 (x : Nat) : aVal_15 (x + 8) = baseTransform 15 (x + 8) + 15 := rfl
@[simp] theorem a_lemma_15_6 (x : Nat) : aVal_15 (x + 10) = baseTransform 15 (x + 10) + 15 := rfl
@[simp] theorem a_lemma_15_7 (x : Nat) : aVal_15 (x + 9) = baseTransform 15 (x + 9) + 15 := rfl
@[simp] theorem a_lemma_15_8 (x : Nat) : aVal_15 (x + 7) = baseTransform 15 (x + 7) + 15 := rfl
@[simp] theorem a_lemma_15_9 (x : Nat) : aVal_15 (x + 6) = baseTransform 15 (x + 6) + 15 := rfl
@[simp] theorem a_lemma_15_10 (x : Nat) : aVal_15 (x + 12) = baseTransform 15 (x + 12) + 15 := rfl
@[simp] theorem a_lemma_15_11 (x : Nat) : aVal_15 (x + 4) = baseTransform 15 (x + 4) + 15 := rfl
theorem a_bound_15 (x y : Nat) (h : x ≤ y) : aVal_15 x ≤ aVal_15 y := by
  simp only [aVal_15]
  have := baseTransform_mono 15 x y h; omega

end

private theorem a_priv_15_0 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_15 a + 36 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_1 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 31 ≤ c) :
    aVal_15 a + 110 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_2 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 31 ≤ c) :
    aVal_15 a + 106 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_3 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_15 a + 66 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_4 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 25 ≤ c) :
    aVal_15 a + 86 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_5 (a b c : Nat) (h1 : a + 20 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_15 a + 100 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_6 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 31 ≤ c) :
    aVal_15 a + 114 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_7 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_15 a + 52 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_8 (a b c : Nat) (h1 : a + 28 ≤ b) (h2 : b + 24 ≤ c) :
    aVal_15 a + 104 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_9 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_15 a + 42 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_10 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_15 a + 94 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_11 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_15 a + 44 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_12 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_15 a + 74 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_13 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 31 ≤ c) :
    aVal_15 a + 86 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_14 (a b c : Nat) (h1 : a + 1 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_15 a + 26 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_15 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_15 a + 48 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_16 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 4 ≤ c) :
    aVal_15 a + 20 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_17 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_15 a + 82 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_18 (a b c : Nat) (h1 : a + 21 ≤ b) (h2 : b + 23 ≤ c) :
    aVal_15 a + 88 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
private theorem a_priv_15_19 (a b c : Nat) (h1 : a + 5 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_15 a + 24 ≤ aVal_15 c := by
  simp only [aVal_15, baseTransform]; omega
