module
public import ModulePkg.Base

public section

@[expose] public def aVal_2 (x : Nat) : Nat := baseTransform 2 x + 2
@[simp] theorem a_lemma_2_0 (x : Nat) : aVal_2 (x + 8) = baseTransform 2 (x + 8) + 2 := rfl
@[simp] theorem a_lemma_2_1 (x : Nat) : aVal_2 (x + 2) = baseTransform 2 (x + 2) + 2 := rfl
@[simp] theorem a_lemma_2_2 (x : Nat) : aVal_2 (x + 11) = baseTransform 2 (x + 11) + 2 := rfl
@[simp] theorem a_lemma_2_3 (x : Nat) : aVal_2 (x + 13) = baseTransform 2 (x + 13) + 2 := rfl
@[simp] theorem a_lemma_2_4 (x : Nat) : aVal_2 (x + 1) = baseTransform 2 (x + 1) + 2 := rfl
@[simp] theorem a_lemma_2_5 (x : Nat) : aVal_2 (x + 13) = baseTransform 2 (x + 13) + 2 := rfl
@[simp] theorem a_lemma_2_6 (x : Nat) : aVal_2 (x + 11) = baseTransform 2 (x + 11) + 2 := rfl
@[simp] theorem a_lemma_2_7 (x : Nat) : aVal_2 (x + 10) = baseTransform 2 (x + 10) + 2 := rfl
@[simp] theorem a_lemma_2_8 (x : Nat) : aVal_2 (x + 1) = baseTransform 2 (x + 1) + 2 := rfl
@[simp] theorem a_lemma_2_9 (x : Nat) : aVal_2 (x + 11) = baseTransform 2 (x + 11) + 2 := rfl
@[simp] theorem a_lemma_2_10 (x : Nat) : aVal_2 (x + 11) = baseTransform 2 (x + 11) + 2 := rfl
@[simp] theorem a_lemma_2_11 (x : Nat) : aVal_2 (x + 5) = baseTransform 2 (x + 5) + 2 := rfl
theorem a_bound_2 (x y : Nat) (h : x ≤ y) : aVal_2 x ≤ aVal_2 y := by
  simp only [aVal_2]
  have := baseTransform_mono 2 x y h; omega

end

private theorem a_priv_2_0 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_2 a + 18 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_1 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_2 a + 30 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_2 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_2 a + 22 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_3 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_2 a + 36 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_4 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_2 a + 46 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_5 (a b c : Nat) (h1 : a + 5 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_2 a + 64 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_6 (a b c : Nat) (h1 : a + 5 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_2 a + 48 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_7 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 13 ≤ c) :
    aVal_2 a + 50 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_8 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_2 a + 64 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_9 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_2 a + 32 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_10 (a b c : Nat) (h1 : a + 21 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_2 a + 62 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_11 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_2 a + 82 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_12 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_2 a + 94 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_13 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 6 ≤ c) :
    aVal_2 a + 42 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_14 (a b c : Nat) (h1 : a + 20 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_2 a + 70 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_15 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_2 a + 48 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_16 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 14 ≤ c) :
    aVal_2 a + 62 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_17 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 11 ≤ c) :
    aVal_2 a + 50 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_18 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_2 a + 66 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
private theorem a_priv_2_19 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_2 a + 52 ≤ aVal_2 c := by
  simp only [aVal_2, baseTransform]; omega
