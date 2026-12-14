module
public import ModulePkg.Base

public section

@[expose] public def aVal_10 (x : Nat) : Nat := baseTransform 10 x + 10
@[simp] theorem a_lemma_10_0 (x : Nat) : aVal_10 (x + 10) = baseTransform 10 (x + 10) + 10 := rfl
@[simp] theorem a_lemma_10_1 (x : Nat) : aVal_10 (x + 9) = baseTransform 10 (x + 9) + 10 := rfl
@[simp] theorem a_lemma_10_2 (x : Nat) : aVal_10 (x + 6) = baseTransform 10 (x + 6) + 10 := rfl
@[simp] theorem a_lemma_10_3 (x : Nat) : aVal_10 (x + 3) = baseTransform 10 (x + 3) + 10 := rfl
@[simp] theorem a_lemma_10_4 (x : Nat) : aVal_10 (x + 13) = baseTransform 10 (x + 13) + 10 := rfl
@[simp] theorem a_lemma_10_5 (x : Nat) : aVal_10 (x + 7) = baseTransform 10 (x + 7) + 10 := rfl
@[simp] theorem a_lemma_10_6 (x : Nat) : aVal_10 (x + 5) = baseTransform 10 (x + 5) + 10 := rfl
@[simp] theorem a_lemma_10_7 (x : Nat) : aVal_10 (x + 12) = baseTransform 10 (x + 12) + 10 := rfl
@[simp] theorem a_lemma_10_8 (x : Nat) : aVal_10 (x + 3) = baseTransform 10 (x + 3) + 10 := rfl
@[simp] theorem a_lemma_10_9 (x : Nat) : aVal_10 (x + 5) = baseTransform 10 (x + 5) + 10 := rfl
@[simp] theorem a_lemma_10_10 (x : Nat) : aVal_10 (x + 7) = baseTransform 10 (x + 7) + 10 := rfl
@[simp] theorem a_lemma_10_11 (x : Nat) : aVal_10 (x + 6) = baseTransform 10 (x + 6) + 10 := rfl
theorem a_bound_10 (x y : Nat) (h : x ≤ y) : aVal_10 x ≤ aVal_10 y := by
  simp only [aVal_10]
  have := baseTransform_mono 10 x y h; omega

end

private theorem a_priv_10_0 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_10 a + 48 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_1 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_10 a + 86 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_2 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 11 ≤ c) :
    aVal_10 a + 52 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_3 (a b c : Nat) (h1 : a + 5 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_10 a + 48 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_4 (a b c : Nat) (h1 : a + 21 ≤ b) (h2 : b + 24 ≤ c) :
    aVal_10 a + 90 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_5 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_10 a + 76 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_6 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 24 ≤ c) :
    aVal_10 a + 94 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_7 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_10 a + 54 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_8 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_10 a + 28 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_9 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_10 a + 56 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_10 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 4 ≤ c) :
    aVal_10 a + 54 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_11 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 24 ≤ c) :
    aVal_10 a + 66 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_12 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 6 ≤ c) :
    aVal_10 a + 46 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_13 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_10 a + 54 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_14 (a b c : Nat) (h1 : a + 1 ≤ b) (h2 : b + 21 ≤ c) :
    aVal_10 a + 44 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_15 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_10 a + 50 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_16 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 25 ≤ c) :
    aVal_10 a + 62 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_17 (a b c : Nat) (h1 : a + 27 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_10 a + 56 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_18 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_10 a + 38 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
private theorem a_priv_10_19 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_10 a + 66 ≤ aVal_10 c := by
  simp only [aVal_10, baseTransform]; omega
