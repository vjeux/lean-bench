module
public import ModulePkg.Base

public section

@[expose] public def aVal_17 (x : Nat) : Nat := baseTransform 17 x + 17
@[simp] theorem a_lemma_17_0 (x : Nat) : aVal_17 (x + 5) = baseTransform 17 (x + 5) + 17 := rfl
@[simp] theorem a_lemma_17_1 (x : Nat) : aVal_17 (x + 13) = baseTransform 17 (x + 13) + 17 := rfl
@[simp] theorem a_lemma_17_2 (x : Nat) : aVal_17 (x + 8) = baseTransform 17 (x + 8) + 17 := rfl
@[simp] theorem a_lemma_17_3 (x : Nat) : aVal_17 (x + 9) = baseTransform 17 (x + 9) + 17 := rfl
@[simp] theorem a_lemma_17_4 (x : Nat) : aVal_17 (x + 2) = baseTransform 17 (x + 2) + 17 := rfl
@[simp] theorem a_lemma_17_5 (x : Nat) : aVal_17 (x + 10) = baseTransform 17 (x + 10) + 17 := rfl
@[simp] theorem a_lemma_17_6 (x : Nat) : aVal_17 (x + 2) = baseTransform 17 (x + 2) + 17 := rfl
@[simp] theorem a_lemma_17_7 (x : Nat) : aVal_17 (x + 13) = baseTransform 17 (x + 13) + 17 := rfl
@[simp] theorem a_lemma_17_8 (x : Nat) : aVal_17 (x + 2) = baseTransform 17 (x + 2) + 17 := rfl
@[simp] theorem a_lemma_17_9 (x : Nat) : aVal_17 (x + 10) = baseTransform 17 (x + 10) + 17 := rfl
@[simp] theorem a_lemma_17_10 (x : Nat) : aVal_17 (x + 2) = baseTransform 17 (x + 2) + 17 := rfl
@[simp] theorem a_lemma_17_11 (x : Nat) : aVal_17 (x + 5) = baseTransform 17 (x + 5) + 17 := rfl
theorem a_bound_17 (x y : Nat) (h : x ≤ y) : aVal_17 x ≤ aVal_17 y := by
  simp only [aVal_17]
  have := baseTransform_mono 17 x y h; omega

end

private theorem a_priv_17_0 (a b c : Nat) (h1 : a + 9 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_17 a + 58 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_1 (a b c : Nat) (h1 : a + 18 ≤ b) (h2 : b + 2 ≤ c) :
    aVal_17 a + 40 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_2 (a b c : Nat) (h1 : a + 27 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_17 a + 106 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_3 (a b c : Nat) (h1 : a + 6 ≤ b) (h2 : b + 17 ≤ c) :
    aVal_17 a + 46 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_4 (a b c : Nat) (h1 : a + 7 ≤ b) (h2 : b + 30 ≤ c) :
    aVal_17 a + 74 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_5 (a b c : Nat) (h1 : a + 21 ≤ b) (h2 : b + 26 ≤ c) :
    aVal_17 a + 94 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_6 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_17 a + 62 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_7 (a b c : Nat) (h1 : a + 3 ≤ b) (h2 : b + 19 ≤ c) :
    aVal_17 a + 44 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_8 (a b c : Nat) (h1 : a + 2 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_17 a + 36 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_9 (a b c : Nat) (h1 : a + 27 ≤ b) (h2 : b + 27 ≤ c) :
    aVal_17 a + 108 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_10 (a b c : Nat) (h1 : a + 16 ≤ b) (h2 : b + 16 ≤ c) :
    aVal_17 a + 64 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_11 (a b c : Nat) (h1 : a + 10 ≤ b) (h2 : b + 18 ≤ c) :
    aVal_17 a + 56 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_12 (a b c : Nat) (h1 : a + 10 ≤ b) (h2 : b + 15 ≤ c) :
    aVal_17 a + 50 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_13 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 12 ≤ c) :
    aVal_17 a + 46 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_14 (a b c : Nat) (h1 : a + 5 ≤ b) (h2 : b + 4 ≤ c) :
    aVal_17 a + 18 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_15 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 22 ≤ c) :
    aVal_17 a + 68 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_16 (a b c : Nat) (h1 : a + 12 ≤ b) (h2 : b + 10 ≤ c) :
    aVal_17 a + 44 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_17 (a b c : Nat) (h1 : a + 11 ≤ b) (h2 : b + 7 ≤ c) :
    aVal_17 a + 36 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_18 (a b c : Nat) (h1 : a + 8 ≤ b) (h2 : b + 20 ≤ c) :
    aVal_17 a + 56 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
private theorem a_priv_17_19 (a b c : Nat) (h1 : a + 10 ≤ b) (h2 : b + 21 ≤ c) :
    aVal_17 a + 62 ≤ aVal_17 c := by
  simp only [aVal_17, baseTransform]; omega
