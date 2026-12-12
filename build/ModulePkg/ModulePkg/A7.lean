module
public import ModulePkg.Base

public section

@[expose] public def aVal_7 (x : Nat) : Nat := baseTransform 7 x + 7
@[simp] theorem a_lemma_7_0 (x : Nat) : aVal_7 (x + 11) = baseTransform 7 (x + 11) + 7 := rfl
@[simp] theorem a_lemma_7_1 (x : Nat) : aVal_7 (x + 1) = baseTransform 7 (x + 1) + 7 := rfl
@[simp] theorem a_lemma_7_2 (x : Nat) : aVal_7 (x + 1) = baseTransform 7 (x + 1) + 7 := rfl
@[simp] theorem a_lemma_7_3 (x : Nat) : aVal_7 (x + 9) = baseTransform 7 (x + 9) + 7 := rfl
@[simp] theorem a_lemma_7_4 (x : Nat) : aVal_7 (x + 8) = baseTransform 7 (x + 8) + 7 := rfl
@[simp] theorem a_lemma_7_5 (x : Nat) : aVal_7 (x + 2) = baseTransform 7 (x + 2) + 7 := rfl
@[simp] theorem a_lemma_7_6 (x : Nat) : aVal_7 (x + 9) = baseTransform 7 (x + 9) + 7 := rfl
@[simp] theorem a_lemma_7_7 (x : Nat) : aVal_7 (x + 6) = baseTransform 7 (x + 6) + 7 := rfl
@[simp] theorem a_lemma_7_8 (x : Nat) : aVal_7 (x + 1) = baseTransform 7 (x + 1) + 7 := rfl
@[simp] theorem a_lemma_7_9 (x : Nat) : aVal_7 (x + 5) = baseTransform 7 (x + 5) + 7 := rfl
@[simp] theorem a_lemma_7_10 (x : Nat) : aVal_7 (x + 13) = baseTransform 7 (x + 13) + 7 := rfl
@[simp] theorem a_lemma_7_11 (x : Nat) : aVal_7 (x + 6) = baseTransform 7 (x + 6) + 7 := rfl
theorem a_bound_7 (x y : Nat) (h : x ≤ y) : aVal_7 x ≤ aVal_7 y := by
  simp only [aVal_7]
  have := baseTransform_mono 7 x y h; omega

end

private theorem a_priv_7_0 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 23 ≤ c) :
    aVal_7 a + 72 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_1 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 29 ≤ c) :
    aVal_7 a + 110 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_2 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_7 a + 42 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_3 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 21 ≤ c) :
    aVal_7 a + 58 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_4 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_7 a + 74 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_5 (a b c : Nat) (h1 : a + 21 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_7 a + 82 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_6 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 14 ≤ c) :
    aVal_7 a + 34 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_7 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 25 ≤ c) :
    aVal_7 a + 82 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_8 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_7 a + 26 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_9 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_7 a + 66 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_10 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_7 a + 80 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_11 (a b c : Nat) (h1 : a + 21 ≤ b) (h2 : b + 29 ≤ c) :
    aVal_7 a + 100 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_12 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 25 ≤ c) :
    aVal_7 a + 88 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_13 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 11 ≤ c) :
    aVal_7 a + 40 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_14 (a b c : Nat) (h1 : a + 21 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_7 a + 94 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_15 (a b c : Nat) (h1 : a + 21 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_7 a + 72 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_16 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_7 a + 26 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_17 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 23 ≤ c) :
    aVal_7 a + 50 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_18 (a b c : Nat) (h1 : a + 5 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_7 a + 64 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
private theorem a_priv_7_19 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 17 ≤ c) :
    aVal_7 a + 66 ≤ aVal_7 c := by
  simp only [aVal_7, baseTransform]; omega
