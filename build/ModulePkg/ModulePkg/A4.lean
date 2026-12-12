module
public import ModulePkg.Base

public section

@[expose] public def aVal_4 (x : Nat) : Nat := baseTransform 4 x + 4
@[simp] theorem a_lemma_4_0 (x : Nat) : aVal_4 (x + 8) = baseTransform 4 (x + 8) + 4 := rfl
@[simp] theorem a_lemma_4_1 (x : Nat) : aVal_4 (x + 1) = baseTransform 4 (x + 1) + 4 := rfl
@[simp] theorem a_lemma_4_2 (x : Nat) : aVal_4 (x + 9) = baseTransform 4 (x + 9) + 4 := rfl
@[simp] theorem a_lemma_4_3 (x : Nat) : aVal_4 (x + 4) = baseTransform 4 (x + 4) + 4 := rfl
@[simp] theorem a_lemma_4_4 (x : Nat) : aVal_4 (x + 6) = baseTransform 4 (x + 6) + 4 := rfl
@[simp] theorem a_lemma_4_5 (x : Nat) : aVal_4 (x + 4) = baseTransform 4 (x + 4) + 4 := rfl
@[simp] theorem a_lemma_4_6 (x : Nat) : aVal_4 (x + 4) = baseTransform 4 (x + 4) + 4 := rfl
@[simp] theorem a_lemma_4_7 (x : Nat) : aVal_4 (x + 2) = baseTransform 4 (x + 2) + 4 := rfl
@[simp] theorem a_lemma_4_8 (x : Nat) : aVal_4 (x + 8) = baseTransform 4 (x + 8) + 4 := rfl
@[simp] theorem a_lemma_4_9 (x : Nat) : aVal_4 (x + 8) = baseTransform 4 (x + 8) + 4 := rfl
@[simp] theorem a_lemma_4_10 (x : Nat) : aVal_4 (x + 3) = baseTransform 4 (x + 3) + 4 := rfl
@[simp] theorem a_lemma_4_11 (x : Nat) : aVal_4 (x + 2) = baseTransform 4 (x + 2) + 4 := rfl
theorem a_bound_4 (x y : Nat) (h : x ≤ y) : aVal_4 x ≤ aVal_4 y := by
  simp only [aVal_4]
  have := baseTransform_mono 4 x y h; omega

end

private theorem a_priv_4_0 (a b c : Nat) (h1 : a + 19 ≤ b) (h2 : b + 14 ≤ c) :
    aVal_4 a + 66 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_1 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_4 a + 88 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_2 (a b c : Nat) (h1 : a + 29 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_4 a + 62 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_3 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 17 ≤ c) :
    aVal_4 a + 52 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_4 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_4 a + 40 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_5 (a b c : Nat) (h1 : a + 1 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_4 a + 42 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_6 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_4 a + 64 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_7 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_4 a + 40 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_8 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_4 a + 26 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_9 (a b c : Nat) (h1 : a + 13 ≤ b) (h2 : b + 25 ≤ c) :
    aVal_4 a + 76 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_10 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_4 a + 54 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_11 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_4 a + 38 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_12 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 31 ≤ c) :
    aVal_4 a + 112 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_13 (a b c : Nat) (h1 : a + 20 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_4 a + 56 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_14 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_4 a + 38 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_15 (a b c : Nat) (h1 : a + 22 ≤ b) (h2 : b + 8 ≤ c) :
    aVal_4 a + 60 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_16 (a b c : Nat) (h1 : a + 23 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_4 a + 70 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_17 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 4 ≤ c) :
    aVal_4 a + 42 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_18 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_4 a + 62 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
private theorem a_priv_4_19 (a b c : Nat) (h1 : a + 4 ≤ b) (h2 : b + 4 ≤ c) :
    aVal_4 a + 16 ≤ aVal_4 c := by
  simp only [aVal_4, baseTransform]; omega
