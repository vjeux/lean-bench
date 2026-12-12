module
public import ModulePkg.Base

public section

@[expose] public def aVal_14 (x : Nat) : Nat := baseTransform 14 x + 14
@[simp] theorem a_lemma_14_0 (x : Nat) : aVal_14 (x + 8) = baseTransform 14 (x + 8) + 14 := rfl
@[simp] theorem a_lemma_14_1 (x : Nat) : aVal_14 (x + 11) = baseTransform 14 (x + 11) + 14 := rfl
@[simp] theorem a_lemma_14_2 (x : Nat) : aVal_14 (x + 5) = baseTransform 14 (x + 5) + 14 := rfl
@[simp] theorem a_lemma_14_3 (x : Nat) : aVal_14 (x + 13) = baseTransform 14 (x + 13) + 14 := rfl
@[simp] theorem a_lemma_14_4 (x : Nat) : aVal_14 (x + 7) = baseTransform 14 (x + 7) + 14 := rfl
@[simp] theorem a_lemma_14_5 (x : Nat) : aVal_14 (x + 3) = baseTransform 14 (x + 3) + 14 := rfl
@[simp] theorem a_lemma_14_6 (x : Nat) : aVal_14 (x + 12) = baseTransform 14 (x + 12) + 14 := rfl
@[simp] theorem a_lemma_14_7 (x : Nat) : aVal_14 (x + 1) = baseTransform 14 (x + 1) + 14 := rfl
@[simp] theorem a_lemma_14_8 (x : Nat) : aVal_14 (x + 5) = baseTransform 14 (x + 5) + 14 := rfl
@[simp] theorem a_lemma_14_9 (x : Nat) : aVal_14 (x + 5) = baseTransform 14 (x + 5) + 14 := rfl
@[simp] theorem a_lemma_14_10 (x : Nat) : aVal_14 (x + 3) = baseTransform 14 (x + 3) + 14 := rfl
@[simp] theorem a_lemma_14_11 (x : Nat) : aVal_14 (x + 9) = baseTransform 14 (x + 9) + 14 := rfl
theorem a_bound_14 (x y : Nat) (h : x ≤ y) : aVal_14 x ≤ aVal_14 y := by
  simp only [aVal_14]
  have := baseTransform_mono 14 x y h; omega

end

private theorem a_priv_14_0 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 21 ≤ c) :
    aVal_14 a + 66 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_1 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 24 ≤ c) :
    aVal_14 a + 76 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_2 (a b c : Nat) (h1 : a + 27 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_14 a + 114 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_3 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_14 a + 58 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_4 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 25 ≤ c) :
    aVal_14 a + 86 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_5 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_14 a + 38 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_6 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_14 a + 86 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_7 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_14 a + 44 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_8 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_14 a + 70 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_9 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_14 a + 38 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_10 (a b c : Nat) (h1 : a + 10 ≤ b) (h2 : b + 23 ≤ c) :
    aVal_14 a + 66 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_11 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_14 a + 44 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_12 (a b c : Nat) (h1 : a + 29 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_14 a + 64 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_13 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_14 a + 26 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_14 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_14 a + 80 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_15 (a b c : Nat) (h1 : a + 20 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_14 a + 84 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_16 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_14 a + 32 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_17 (a b c : Nat) (h1 : a + 20 ≤ b) (h2 : b + 17 ≤ c) :
    aVal_14 a + 74 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_18 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_14 a + 94 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
private theorem a_priv_14_19 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_14 a + 90 ≤ aVal_14 c := by
  simp only [aVal_14, baseTransform]; omega
