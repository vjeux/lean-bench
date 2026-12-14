module
public import ModulePkg.Base

public section

@[expose] public def aVal_13 (x : Nat) : Nat := baseTransform 13 x + 13
@[simp] theorem a_lemma_13_0 (x : Nat) : aVal_13 (x + 6) = baseTransform 13 (x + 6) + 13 := rfl
@[simp] theorem a_lemma_13_1 (x : Nat) : aVal_13 (x + 2) = baseTransform 13 (x + 2) + 13 := rfl
@[simp] theorem a_lemma_13_2 (x : Nat) : aVal_13 (x + 13) = baseTransform 13 (x + 13) + 13 := rfl
@[simp] theorem a_lemma_13_3 (x : Nat) : aVal_13 (x + 8) = baseTransform 13 (x + 8) + 13 := rfl
@[simp] theorem a_lemma_13_4 (x : Nat) : aVal_13 (x + 10) = baseTransform 13 (x + 10) + 13 := rfl
@[simp] theorem a_lemma_13_5 (x : Nat) : aVal_13 (x + 5) = baseTransform 13 (x + 5) + 13 := rfl
@[simp] theorem a_lemma_13_6 (x : Nat) : aVal_13 (x + 8) = baseTransform 13 (x + 8) + 13 := rfl
@[simp] theorem a_lemma_13_7 (x : Nat) : aVal_13 (x + 8) = baseTransform 13 (x + 8) + 13 := rfl
@[simp] theorem a_lemma_13_8 (x : Nat) : aVal_13 (x + 12) = baseTransform 13 (x + 12) + 13 := rfl
@[simp] theorem a_lemma_13_9 (x : Nat) : aVal_13 (x + 2) = baseTransform 13 (x + 2) + 13 := rfl
@[simp] theorem a_lemma_13_10 (x : Nat) : aVal_13 (x + 6) = baseTransform 13 (x + 6) + 13 := rfl
@[simp] theorem a_lemma_13_11 (x : Nat) : aVal_13 (x + 7) = baseTransform 13 (x + 7) + 13 := rfl
theorem a_bound_13 (x y : Nat) (h : x ≤ y) : aVal_13 x ≤ aVal_13 y := by
  simp only [aVal_13]
  have := baseTransform_mono 13 x y h; omega

end

private theorem a_priv_13_0 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_13 a + 52 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_1 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 4 ≤ c) :
    aVal_13 a + 58 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_2 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_13 a + 78 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_3 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 11 ≤ c) :
    aVal_13 a + 34 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_4 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 21 ≤ c) :
    aVal_13 a + 50 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_5 (a b c : Nat) (h1 : a + 28 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_13 a + 80 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_6 (a b c : Nat) (h1 : a + 29 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_13 a + 68 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_7 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_13 a + 68 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_8 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 23 ≤ c) :
    aVal_13 a + 64 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_9 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_13 a + 30 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_10 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 6 ≤ c) :
    aVal_13 a + 48 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_11 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_13 a + 54 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_12 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 28 ≤ c) :
    aVal_13 a + 72 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_13 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_13 a + 32 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_14 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_13 a + 76 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_15 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 14 ≤ c) :
    aVal_13 a + 42 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_16 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_13 a + 100 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_17 (a b c : Nat) (h1 : a + 26 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_13 a + 90 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_18 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_13 a + 34 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
private theorem a_priv_13_19 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_13 a + 76 ≤ aVal_13 c := by
  simp only [aVal_13, baseTransform]; omega
