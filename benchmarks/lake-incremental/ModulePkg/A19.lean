module
public import ModulePkg.Base

public section

@[expose] public def aVal_19 (x : Nat) : Nat := baseTransform 19 x + 19
@[simp] theorem a_lemma_19_0 (x : Nat) : aVal_19 (x + 11) = baseTransform 19 (x + 11) + 19 := rfl
@[simp] theorem a_lemma_19_1 (x : Nat) : aVal_19 (x + 13) = baseTransform 19 (x + 13) + 19 := rfl
@[simp] theorem a_lemma_19_2 (x : Nat) : aVal_19 (x + 8) = baseTransform 19 (x + 8) + 19 := rfl
@[simp] theorem a_lemma_19_3 (x : Nat) : aVal_19 (x + 11) = baseTransform 19 (x + 11) + 19 := rfl
@[simp] theorem a_lemma_19_4 (x : Nat) : aVal_19 (x + 11) = baseTransform 19 (x + 11) + 19 := rfl
@[simp] theorem a_lemma_19_5 (x : Nat) : aVal_19 (x + 8) = baseTransform 19 (x + 8) + 19 := rfl
@[simp] theorem a_lemma_19_6 (x : Nat) : aVal_19 (x + 2) = baseTransform 19 (x + 2) + 19 := rfl
@[simp] theorem a_lemma_19_7 (x : Nat) : aVal_19 (x + 6) = baseTransform 19 (x + 6) + 19 := rfl
@[simp] theorem a_lemma_19_8 (x : Nat) : aVal_19 (x + 2) = baseTransform 19 (x + 2) + 19 := rfl
@[simp] theorem a_lemma_19_9 (x : Nat) : aVal_19 (x + 11) = baseTransform 19 (x + 11) + 19 := rfl
@[simp] theorem a_lemma_19_10 (x : Nat) : aVal_19 (x + 12) = baseTransform 19 (x + 12) + 19 := rfl
@[simp] theorem a_lemma_19_11 (x : Nat) : aVal_19 (x + 7) = baseTransform 19 (x + 7) + 19 := rfl
theorem a_bound_19 (x y : Nat) (h : x ≤ y) : aVal_19 x ≤ aVal_19 y := by
  simp only [aVal_19]
  have := baseTransform_mono 19 x y h; omega

end

private theorem a_priv_19_0 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_19 a + 62 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_1 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_19 a + 54 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_2 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_19 a + 24 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_3 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 1 ≤ c) :
    aVal_19 a + 30 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_4 (a b c : Nat) (h1 : a + 27 ≤ b) (h2 : b + 21 ≤ c) :
    aVal_19 a + 96 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_5 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 3 ≤ c) :
    aVal_19 a + 40 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_6 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 21 ≤ c) :
    aVal_19 a + 70 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_7 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_19 a + 74 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_8 (a b c : Nat) (h1 : a + 25 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_19 a + 94 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_9 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_19 a + 42 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_10 (a b c : Nat) (h1 : a + 29 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_19 a + 88 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_11 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_19 a + 32 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_12 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_19 a + 34 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_13 (a b c : Nat) (h1 : a + 17 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_19 a + 88 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_14 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_19 a + 64 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_15 (a b c : Nat) (h1 : a + 15 ≤ b) (h2 : b + 13 ≤ c) :
    aVal_19 a + 56 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_16 (a b c : Nat) (h1 : a + 14 ≤ b) (h2 : b + 14 ≤ c) :
    aVal_19 a + 56 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_17 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 24 ≤ c) :
    aVal_19 a + 84 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_18 (a b c : Nat) (h1 : a + 28 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_19 a + 66 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
private theorem a_priv_19_19 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 5 ≤ c) :
    aVal_19 a + 16 ≤ aVal_19 c := by
  simp only [aVal_19, baseTransform]; omega
