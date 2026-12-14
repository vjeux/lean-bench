module
public import ModulePkg.Base

public section

@[expose] public def aVal_5 (x : Nat) : Nat := baseTransform 5 x + 5
@[simp] theorem a_lemma_5_0 (x : Nat) : aVal_5 (x + 4) = baseTransform 5 (x + 4) + 5 := rfl
@[simp] theorem a_lemma_5_1 (x : Nat) : aVal_5 (x + 4) = baseTransform 5 (x + 4) + 5 := rfl
@[simp] theorem a_lemma_5_2 (x : Nat) : aVal_5 (x + 10) = baseTransform 5 (x + 10) + 5 := rfl
@[simp] theorem a_lemma_5_3 (x : Nat) : aVal_5 (x + 13) = baseTransform 5 (x + 13) + 5 := rfl
@[simp] theorem a_lemma_5_4 (x : Nat) : aVal_5 (x + 9) = baseTransform 5 (x + 9) + 5 := rfl
@[simp] theorem a_lemma_5_5 (x : Nat) : aVal_5 (x + 13) = baseTransform 5 (x + 13) + 5 := rfl
@[simp] theorem a_lemma_5_6 (x : Nat) : aVal_5 (x + 5) = baseTransform 5 (x + 5) + 5 := rfl
@[simp] theorem a_lemma_5_7 (x : Nat) : aVal_5 (x + 2) = baseTransform 5 (x + 2) + 5 := rfl
@[simp] theorem a_lemma_5_8 (x : Nat) : aVal_5 (x + 3) = baseTransform 5 (x + 3) + 5 := rfl
@[simp] theorem a_lemma_5_9 (x : Nat) : aVal_5 (x + 12) = baseTransform 5 (x + 12) + 5 := rfl
@[simp] theorem a_lemma_5_10 (x : Nat) : aVal_5 (x + 7) = baseTransform 5 (x + 7) + 5 := rfl
@[simp] theorem a_lemma_5_11 (x : Nat) : aVal_5 (x + 2) = baseTransform 5 (x + 2) + 5 := rfl
theorem a_bound_5 (x y : Nat) (h : x ≤ y) : aVal_5 x ≤ aVal_5 y := by
  simp only [aVal_5]
  have := baseTransform_mono 5 x y h; omega

end

private theorem a_priv_5_0 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_5 a + 82 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_1 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_5 a + 38 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_2 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_5 a + 80 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_3 (a b c : Nat) (h1 : a + 1 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_5 a + 46 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_4 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 11 ≤ c) :
    aVal_5 a + 26 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_5 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_5 a + 68 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_6 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_5 a + 78 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_7 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_5 a + 42 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_8 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_5 a + 42 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_9 (a b c : Nat) (h1 : a + 10 ≤ b) (h2 : b + 29 ≤ c) :
    aVal_5 a + 78 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_10 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_5 a + 64 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_11 (a b c : Nat) (h1 : a + 29 ≤ b) (h2 : b + 13 ≤ c) :
    aVal_5 a + 84 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_12 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_5 a + 24 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_13 (a b c : Nat) (h1 : a + 1 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_5 a + 12 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_14 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_5 a + 52 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_15 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_5 a + 104 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_16 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 11 ≤ c) :
    aVal_5 a + 36 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_17 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_5 a + 62 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_18 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_5 a + 38 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
private theorem a_priv_5_19 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_5 a + 40 ≤ aVal_5 c := by
  simp only [aVal_5, baseTransform]; omega
