module
public import ModulePkg.Base

public section

@[expose] public def aVal_9 (x : Nat) : Nat := baseTransform 9 x + 9
@[simp] theorem a_lemma_9_0 (x : Nat) : aVal_9 (x + 6) = baseTransform 9 (x + 6) + 9 := rfl
@[simp] theorem a_lemma_9_1 (x : Nat) : aVal_9 (x + 13) = baseTransform 9 (x + 13) + 9 := rfl
@[simp] theorem a_lemma_9_2 (x : Nat) : aVal_9 (x + 9) = baseTransform 9 (x + 9) + 9 := rfl
@[simp] theorem a_lemma_9_3 (x : Nat) : aVal_9 (x + 6) = baseTransform 9 (x + 6) + 9 := rfl
@[simp] theorem a_lemma_9_4 (x : Nat) : aVal_9 (x + 7) = baseTransform 9 (x + 7) + 9 := rfl
@[simp] theorem a_lemma_9_5 (x : Nat) : aVal_9 (x + 5) = baseTransform 9 (x + 5) + 9 := rfl
@[simp] theorem a_lemma_9_6 (x : Nat) : aVal_9 (x + 3) = baseTransform 9 (x + 3) + 9 := rfl
@[simp] theorem a_lemma_9_7 (x : Nat) : aVal_9 (x + 4) = baseTransform 9 (x + 4) + 9 := rfl
@[simp] theorem a_lemma_9_8 (x : Nat) : aVal_9 (x + 9) = baseTransform 9 (x + 9) + 9 := rfl
@[simp] theorem a_lemma_9_9 (x : Nat) : aVal_9 (x + 9) = baseTransform 9 (x + 9) + 9 := rfl
@[simp] theorem a_lemma_9_10 (x : Nat) : aVal_9 (x + 4) = baseTransform 9 (x + 4) + 9 := rfl
@[simp] theorem a_lemma_9_11 (x : Nat) : aVal_9 (x + 1) = baseTransform 9 (x + 1) + 9 := rfl
theorem a_bound_9 (x y : Nat) (h : x ≤ y) : aVal_9 x ≤ aVal_9 y := by
  simp only [aVal_9]
  have := baseTransform_mono 9 x y h; omega

end

private theorem a_priv_9_0 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_9 a + 104 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_1 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_9 a + 74 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_2 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_9 a + 66 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_3 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_9 a + 68 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_4 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 14 ≤ c) :
    aVal_9 a + 32 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_5 (a b c : Nat) (h1 : a + 21 ≤ b) (h2 : b + 14 ≤ c) :
    aVal_9 a + 70 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_6 (a b c : Nat) (h1 : a + 24 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_9 a + 92 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_7 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_9 a + 50 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_8 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 31 ≤ c) :
    aVal_9 a + 78 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_9 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_9 a + 60 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_10 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_9 a + 68 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_11 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_9 a + 74 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_12 (a b c : Nat) (h1 : a + 1 ≤ b) (h2 : b + 21 ≤ c) :
    aVal_9 a + 44 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_13 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 13 ≤ c) :
    aVal_9 a + 62 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_14 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 9 ≤ c) :
    aVal_9 a + 26 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_15 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_9 a + 56 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_16 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 21 ≤ c) :
    aVal_9 a + 76 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_17 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 6 ≤ c) :
    aVal_9 a + 58 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_18 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_9 a + 92 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
private theorem a_priv_9_19 (a b c : Nat) (h1 : a + 10 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_9 a + 30 ≤ aVal_9 c := by
  simp only [aVal_9, baseTransform]; omega
