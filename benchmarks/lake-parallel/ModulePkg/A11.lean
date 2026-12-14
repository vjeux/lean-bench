module
public import ModulePkg.Base

public section

@[expose] public def aVal_11 (x : Nat) : Nat := baseTransform 11 x + 11
@[simp] theorem a_lemma_11_0 (x : Nat) : aVal_11 (x + 7) = baseTransform 11 (x + 7) + 11 := rfl
@[simp] theorem a_lemma_11_1 (x : Nat) : aVal_11 (x + 10) = baseTransform 11 (x + 10) + 11 := rfl
@[simp] theorem a_lemma_11_2 (x : Nat) : aVal_11 (x + 6) = baseTransform 11 (x + 6) + 11 := rfl
@[simp] theorem a_lemma_11_3 (x : Nat) : aVal_11 (x + 6) = baseTransform 11 (x + 6) + 11 := rfl
@[simp] theorem a_lemma_11_4 (x : Nat) : aVal_11 (x + 4) = baseTransform 11 (x + 4) + 11 := rfl
@[simp] theorem a_lemma_11_5 (x : Nat) : aVal_11 (x + 1) = baseTransform 11 (x + 1) + 11 := rfl
@[simp] theorem a_lemma_11_6 (x : Nat) : aVal_11 (x + 7) = baseTransform 11 (x + 7) + 11 := rfl
@[simp] theorem a_lemma_11_7 (x : Nat) : aVal_11 (x + 1) = baseTransform 11 (x + 1) + 11 := rfl
@[simp] theorem a_lemma_11_8 (x : Nat) : aVal_11 (x + 8) = baseTransform 11 (x + 8) + 11 := rfl
@[simp] theorem a_lemma_11_9 (x : Nat) : aVal_11 (x + 2) = baseTransform 11 (x + 2) + 11 := rfl
@[simp] theorem a_lemma_11_10 (x : Nat) : aVal_11 (x + 13) = baseTransform 11 (x + 13) + 11 := rfl
@[simp] theorem a_lemma_11_11 (x : Nat) : aVal_11 (x + 6) = baseTransform 11 (x + 6) + 11 := rfl
theorem a_bound_11 (x y : Nat) (h : x ≤ y) : aVal_11 x ≤ aVal_11 y := by
  simp only [aVal_11]
  have := baseTransform_mono 11 x y h; omega

end

private theorem a_priv_11_0 (a b c : Nat) (h1 : a + 27 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_11 a + 74 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_1 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_11 a + 66 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_2 (a b c : Nat) (h1 : a + 20 ≤ b) (h2 : b + 17 ≤ c) :
    aVal_11 a + 74 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_3 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 13 ≤ c) :
    aVal_11 a + 78 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_4 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_11 a + 100 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_5 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 13 ≤ c) :
    aVal_11 a + 62 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_6 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_11 a + 52 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_7 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 14 ≤ c) :
    aVal_11 a + 40 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_8 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_11 a + 68 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_9 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 23 ≤ c) :
    aVal_11 a + 80 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_10 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 17 ≤ c) :
    aVal_11 a + 52 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_11 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_11 a + 86 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_12 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 6 ≤ c) :
    aVal_11 a + 64 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_13 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_11 a + 34 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_14 (a b c : Nat) (h1 : a + 28 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_11 a + 96 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_15 (a b c : Nat) (h1 : a + 28 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_11 a + 62 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_16 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 25 ≤ c) :
    aVal_11 a + 72 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_17 (a b c : Nat) (h1 : a + 28 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_11 a + 58 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_18 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_11 a + 58 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
private theorem a_priv_11_19 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 24 ≤ c) :
    aVal_11 a + 72 ≤ aVal_11 c := by
  simp only [aVal_11, baseTransform]; omega
