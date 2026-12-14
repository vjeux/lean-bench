module
public import ModulePkg.Base

public section

@[expose] public def aVal_8 (x : Nat) : Nat := baseTransform 8 x + 8
@[simp] theorem a_lemma_8_0 (x : Nat) : aVal_8 (x + 4) = baseTransform 8 (x + 4) + 8 := rfl
@[simp] theorem a_lemma_8_1 (x : Nat) : aVal_8 (x + 3) = baseTransform 8 (x + 3) + 8 := rfl
@[simp] theorem a_lemma_8_2 (x : Nat) : aVal_8 (x + 6) = baseTransform 8 (x + 6) + 8 := rfl
@[simp] theorem a_lemma_8_3 (x : Nat) : aVal_8 (x + 8) = baseTransform 8 (x + 8) + 8 := rfl
@[simp] theorem a_lemma_8_4 (x : Nat) : aVal_8 (x + 5) = baseTransform 8 (x + 5) + 8 := rfl
@[simp] theorem a_lemma_8_5 (x : Nat) : aVal_8 (x + 8) = baseTransform 8 (x + 8) + 8 := rfl
@[simp] theorem a_lemma_8_6 (x : Nat) : aVal_8 (x + 12) = baseTransform 8 (x + 12) + 8 := rfl
@[simp] theorem a_lemma_8_7 (x : Nat) : aVal_8 (x + 8) = baseTransform 8 (x + 8) + 8 := rfl
@[simp] theorem a_lemma_8_8 (x : Nat) : aVal_8 (x + 3) = baseTransform 8 (x + 3) + 8 := rfl
@[simp] theorem a_lemma_8_9 (x : Nat) : aVal_8 (x + 1) = baseTransform 8 (x + 1) + 8 := rfl
@[simp] theorem a_lemma_8_10 (x : Nat) : aVal_8 (x + 10) = baseTransform 8 (x + 10) + 8 := rfl
@[simp] theorem a_lemma_8_11 (x : Nat) : aVal_8 (x + 4) = baseTransform 8 (x + 4) + 8 := rfl
theorem a_bound_8 (x y : Nat) (h : x ≤ y) : aVal_8 x ≤ aVal_8 y := by
  simp only [aVal_8]
  have := baseTransform_mono 8 x y h; omega

end

private theorem a_priv_8_0 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_8 a + 62 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_1 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_8 a + 24 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_2 (a b c : Nat) (h1 : a + 27 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_8 a + 114 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_3 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_8 a + 66 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_4 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_8 a + 66 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_5 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_8 a + 66 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_6 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_8 a + 34 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_7 (a b c : Nat) (h1 : a + 10 ≤ b) (h2 : b + 4 ≤ c) :
    aVal_8 a + 28 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_8 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_8 a + 52 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_9 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_8 a + 52 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_10 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_8 a + 66 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_11 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_8 a + 54 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_12 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_8 a + 34 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_13 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_8 a + 34 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_14 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 31 ≤ c) :
    aVal_8 a + 94 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_15 (a b c : Nat) (h1 : a + 5 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_8 a + 62 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_16 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 23 ≤ c) :
    aVal_8 a + 62 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_17 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_8 a + 56 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_18 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_8 a + 40 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
private theorem a_priv_8_19 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_8 a + 54 ≤ aVal_8 c := by
  simp only [aVal_8, baseTransform]; omega
