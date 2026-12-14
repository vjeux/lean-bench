module
public import ModulePkg.Base

public section

@[expose] public def aVal_3 (x : Nat) : Nat := baseTransform 3 x + 3
@[simp] theorem a_lemma_3_0 (x : Nat) : aVal_3 (x + 4) = baseTransform 3 (x + 4) + 3 := rfl
@[simp] theorem a_lemma_3_1 (x : Nat) : aVal_3 (x + 6) = baseTransform 3 (x + 6) + 3 := rfl
@[simp] theorem a_lemma_3_2 (x : Nat) : aVal_3 (x + 10) = baseTransform 3 (x + 10) + 3 := rfl
@[simp] theorem a_lemma_3_3 (x : Nat) : aVal_3 (x + 6) = baseTransform 3 (x + 6) + 3 := rfl
@[simp] theorem a_lemma_3_4 (x : Nat) : aVal_3 (x + 11) = baseTransform 3 (x + 11) + 3 := rfl
@[simp] theorem a_lemma_3_5 (x : Nat) : aVal_3 (x + 9) = baseTransform 3 (x + 9) + 3 := rfl
@[simp] theorem a_lemma_3_6 (x : Nat) : aVal_3 (x + 10) = baseTransform 3 (x + 10) + 3 := rfl
@[simp] theorem a_lemma_3_7 (x : Nat) : aVal_3 (x + 3) = baseTransform 3 (x + 3) + 3 := rfl
@[simp] theorem a_lemma_3_8 (x : Nat) : aVal_3 (x + 6) = baseTransform 3 (x + 6) + 3 := rfl
@[simp] theorem a_lemma_3_9 (x : Nat) : aVal_3 (x + 10) = baseTransform 3 (x + 10) + 3 := rfl
@[simp] theorem a_lemma_3_10 (x : Nat) : aVal_3 (x + 11) = baseTransform 3 (x + 11) + 3 := rfl
@[simp] theorem a_lemma_3_11 (x : Nat) : aVal_3 (x + 10) = baseTransform 3 (x + 10) + 3 := rfl
theorem a_bound_3 (x y : Nat) (h : x ≤ y) : aVal_3 x ≤ aVal_3 y := by
  simp only [aVal_3]
  have := baseTransform_mono 3 x y h; omega

end

private theorem a_priv_3_0 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 25 ≤ c) :
    aVal_3 a + 84 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_1 (a b c : Nat) (h1 : a + 28 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_3 a + 86 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_2 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 11 ≤ c) :
    aVal_3 a + 74 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_3 (a b c : Nat) (h1 : a + 28 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_3 a + 66 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_4 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_3 a + 50 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_5 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 23 ≤ c) :
    aVal_3 a + 90 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_6 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_3 a + 54 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_7 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 24 ≤ c) :
    aVal_3 a + 94 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_8 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_3 a + 36 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_9 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_3 a + 76 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_10 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_3 a + 68 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_11 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_3 a + 84 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_12 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 4 ≤ c) :
    aVal_3 a + 46 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_13 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 29 ≤ c) :
    aVal_3 a + 72 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_14 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_3 a + 68 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_15 (a b c : Nat) (h1 : a + 20 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_3 a + 100 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_16 (a b c : Nat) (h1 : a + 1 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_3 a + 8 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_17 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 24 ≤ c) :
    aVal_3 a + 70 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_18 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_3 a + 54 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
private theorem a_priv_3_19 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_3 a + 96 ≤ aVal_3 c := by
  simp only [aVal_3, baseTransform]; omega
