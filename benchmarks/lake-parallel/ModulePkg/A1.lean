module
public import ModulePkg.Base

public section

@[expose] public def aVal_1 (x : Nat) : Nat := baseTransform 1 x + 1
@[simp] theorem a_lemma_1_0 (x : Nat) : aVal_1 (x + 9) = baseTransform 1 (x + 9) + 1 := rfl
@[simp] theorem a_lemma_1_1 (x : Nat) : aVal_1 (x + 10) = baseTransform 1 (x + 10) + 1 := rfl
@[simp] theorem a_lemma_1_2 (x : Nat) : aVal_1 (x + 5) = baseTransform 1 (x + 5) + 1 := rfl
@[simp] theorem a_lemma_1_3 (x : Nat) : aVal_1 (x + 4) = baseTransform 1 (x + 4) + 1 := rfl
@[simp] theorem a_lemma_1_4 (x : Nat) : aVal_1 (x + 13) = baseTransform 1 (x + 13) + 1 := rfl
@[simp] theorem a_lemma_1_5 (x : Nat) : aVal_1 (x + 2) = baseTransform 1 (x + 2) + 1 := rfl
@[simp] theorem a_lemma_1_6 (x : Nat) : aVal_1 (x + 6) = baseTransform 1 (x + 6) + 1 := rfl
@[simp] theorem a_lemma_1_7 (x : Nat) : aVal_1 (x + 11) = baseTransform 1 (x + 11) + 1 := rfl
@[simp] theorem a_lemma_1_8 (x : Nat) : aVal_1 (x + 6) = baseTransform 1 (x + 6) + 1 := rfl
@[simp] theorem a_lemma_1_9 (x : Nat) : aVal_1 (x + 5) = baseTransform 1 (x + 5) + 1 := rfl
@[simp] theorem a_lemma_1_10 (x : Nat) : aVal_1 (x + 7) = baseTransform 1 (x + 7) + 1 := rfl
@[simp] theorem a_lemma_1_11 (x : Nat) : aVal_1 (x + 11) = baseTransform 1 (x + 11) + 1 := rfl
theorem a_bound_1 (x y : Nat) (h : x ≤ y) : aVal_1 x ≤ aVal_1 y := by
  simp only [aVal_1]
  have := baseTransform_mono 1 x y h; omega

end

private theorem a_priv_1_0 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_1 a + 70 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_1 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 31 ≤ c) :
    aVal_1 a + 92 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_2 (a b c : Nat) (h1 : a + 1 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_1 a + 40 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_3 (a b c : Nat) (h1 : a + 21 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_1 a + 48 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_4 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 23 ≤ c) :
    aVal_1 a + 98 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_5 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_1 a + 38 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_6 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_1 a + 16 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_7 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 6 ≤ c) :
    aVal_1 a + 50 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_8 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_1 a + 56 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_9 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_1 a + 88 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_10 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 17 ≤ c) :
    aVal_1 a + 58 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_11 (a b c : Nat) (h1 : a + 28 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_1 a + 96 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_12 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_1 a + 108 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_13 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_1 a + 90 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_14 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_1 a + 18 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_15 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_1 a + 64 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_16 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_1 a + 86 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_17 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_1 a + 24 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_18 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_1 a + 82 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
private theorem a_priv_1_19 (a b c : Nat) (h1 : a + 27 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_1 a + 110 ≤ aVal_1 c := by
  simp only [aVal_1, baseTransform]; omega
